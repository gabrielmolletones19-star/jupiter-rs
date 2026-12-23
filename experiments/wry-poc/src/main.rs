//! Jupiter Wry PoC — navegador mínimo de escritorio con `wry` + `tao`.
//!
//! Windows: WebView2 (Edge/Chromium del sistema) como webview hijo dentro de una
//! ventana nativa de `tao`. Linux: WebKitGTK (según features de webkit2gtk)
//! montado con `build_gtk` sobre un `gtk::Fixed`.
//!
//! Estructura: una WebView hija para la barra (`chrome.html`) más N pestañas de
//! contenido (`start.html`, fixture local `fixture_html()` o una URL), todas en el
//! mismo `WebContext` (perfil temporal).
//!
//! Modos de prueba:
//!   --tabs N            abre N pestañas (1..=9); sin URL, todas son fixtures locales.
//!   --policy hide       (defecto) oculta la pestaña inactiva con set_visible(false).
//!   --policy discard    destruye la WebView oculta y la recrea al volver a la pestaña.
//!   --cycle-tabs        recorre automáticamente todas las pestañas (para probar discard).
//!   --smoke / --close-after-ms N   autocierra para medir arranque/memoria.
//!
//! Los callbacks de WebView (IPC, título, carga) no tocan WebViews directamente:
//! encolan comandos y despiertan el bucle de `tao` con un `UserEvent`, que es quien
//! crea/destruye WebViews con acceso a `Window`, `Mount` y `WebContext`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{ElementState, Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::keyboard::{KeyCode, ModifiersState};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::{Window, WindowBuilder};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const CHROME_H: f64 = 46.0;
const FIXTURE_PREFIX: &str = "about:poc-fixture-";

/// Atajos dentro del contenido: el WebView2 (Windows) tiene su propio HWND y los
/// eventos de teclado no siempre llegan al bucle de `tao`, así que los capturamos
/// con un listener en fase de captura y los mandamos por IPC al host Rust.
const CONTENT_INIT_SCRIPT: &str = r#"
(function () {
  if (window.top !== window) return;
  window.addEventListener("keydown", function (e) {
    if (e.key === "F5") { e.preventDefault(); window.ipc.postMessage("reload"); }
    else if (e.key === "F12") { e.preventDefault(); window.ipc.postMessage("devtools"); }
    else if (e.key === "F6" || (e.ctrlKey && e.key.toLowerCase() === "l")) {
      e.preventDefault(); window.ipc.postMessage("focus-url");
    } else if (e.ctrlKey && e.key === "Tab") {
      e.preventDefault(); window.ipc.postMessage("cycle-tab");
    } else if (e.ctrlKey && e.key >= "1" && e.key <= "9") {
      e.preventDefault(); window.ipc.postMessage("tab|" + (parseInt(e.key, 10) - 1));
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault(); window.ipc.postMessage("back");
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault(); window.ipc.postMessage("forward");
    }
  }, true);
})();
"#;

struct Tab {
    /// `None` = pestaña descartada (política `discard`): se recrea al activarla.
    webview: Option<Rc<WebView>>,
    /// Spec/URL de la pestaña: `about:start`, `about:poc-fixture-N` o URL remota.
    url: String,
    title: String,
    loaded: bool,
}

struct State {
    chrome: Option<Rc<WebView>>,
    tabs: Vec<Tab>,
    active: usize,
    size: LogicalSize<f64>,
    chrome_loaded: bool,
    start: Instant,
    wanted_title: Option<String>,
    pending: VecDeque<String>,
    discard: bool,
    first_content_reported: bool,
}

type Shared = Rc<RefCell<State>>;

enum UserEvent {
    AutoClose,
    ProcessCommands,
    DiscardHidden,
    SwitchTab(usize),
}

fn bounds(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
    }
}

fn chrome_bounds(size: LogicalSize<f64>) -> Rect {
    bounds(0.0, 0.0, size.width, CHROME_H)
}

fn content_bounds(size: LogicalSize<f64>) -> Rect {
    bounds(0.0, CHROME_H, size.width, (size.height - CHROME_H).max(1.0))
}

/// Escapa una cadena como literal JS (comillas dobles).
fn js_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn normalize_url(input: &str) -> String {
    let t = input.trim();
    if t.starts_with("http://")
        || t.starts_with("https://")
        || t.starts_with("file://")
        || t.starts_with("about:")
        || t.starts_with("data:")
    {
        t.to_string()
    } else if t.contains('.') && !t.contains(' ') {
        format!("https://{t}")
    } else {
        format!("https://www.google.com/search?q={}", t.replace(' ', "+"))
    }
}

fn is_start_spec(spec: &str) -> bool {
    let t = spec.trim();
    t.is_empty() || t == "about:start"
}

fn fixture_index(spec: &str) -> Option<usize> {
    spec.trim()
        .strip_prefix(FIXTURE_PREFIX)
        .and_then(|n| n.parse::<usize>().ok())
}

/// Página local determinista (sin red) para medir memoria/arranque con N pestañas.
fn fixture_html(n: usize) -> String {
    let mut cards = String::new();
    for i in 0..500 {
        cards.push_str(&format!(
            "<article class=\"card\"><h3>Nota {i} · fixture {n}</h3>\
             <p>Contenido local de prueba para medir el coste de una pestaña en wry. \
             Texto repetido con número {i} para que el DOM no sea trivial.</p></article>"
        ));
    }
    format!(
        "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">\
         <title>Fixture {n} - Jupiter Wry PoC</title>\
         <style>\
         :root{{color-scheme:dark}}body{{margin:0;font:14px system-ui,sans-serif;background:#0f1115;color:#e8eaed}}\
         header{{padding:22px 28px;border-bottom:1px solid #30343b}}\
         h1{{margin:0 0 6px;font-size:22px}}p.sub{{margin:0;color:#9aa0a6}}\
         .grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:10px;padding:18px 28px 40px}}\
         .card{{background:#1a1d23;border:1px solid #2c313a;border-radius:10px;padding:12px 14px}}\
         .card h3{{margin:0 0 6px;font-size:13.5px;color:#c6d4f7}}\
         .card p{{margin:0;color:#9aa0a6;font-size:12.5px;line-height:1.45}}\
         </style></head><body>\
         <header><h1>Fixture local {n}</h1><p class=\"sub\">Página determinista de la PoC wry · 500 tarjetas · sin red</p></header>\
         <main class=\"grid\">{cards}</main>\
         <script>window.__fixture = {{ id: {n}, cards: 500 }};</script>\
         </body></html>"
    )
}

/// Actualiza la barra HTML (URL, título nativo, pestañas y activa).
fn update_chrome(state: &Shared) {
    let (script, chrome) = {
        let mut s = state.borrow_mut();
        let active_tab = s.tabs.get(s.active);
        let url = active_tab.map(|t| t.url.as_str()).unwrap_or("");
        let title = active_tab.map(|t| t.title.as_str()).unwrap_or("Jupiter Wry PoC");
        let titles: Vec<String> = s
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let label = if t.title.trim().is_empty() {
                    format!("Pestaña {}", i + 1)
                } else {
                    t.title.clone()
                };
                js_str(&label)
            })
            .collect();
        let script = format!(
            "window.setChrome({}, {}, {}, [{}])",
            js_str(url),
            js_str(title),
            s.active,
            titles.join(",")
        );
        let native_title = if title.is_empty() {
            "Jupiter Wry PoC".to_string()
        } else {
            title.to_string()
        };
        s.wanted_title = Some(native_title);
        (script, s.chrome.clone())
    };
    if let Some(chrome) = chrome {
        let _ = chrome.evaluate_script(&script);
    }
}

fn enqueue(state: &Shared, proxy: &EventLoopProxy<UserEvent>, cmd: &str) {
    if cmd.trim().is_empty() {
        return;
    }
    state.borrow_mut().pending.push_back(cmd.trim().to_string());
    let _ = proxy.send_event(UserEvent::ProcessCommands);
}

fn active_wv(state: &Shared) -> Option<Rc<WebView>> {
    let s = state.borrow();
    s.tabs.get(s.active).and_then(|t| t.webview.clone())
}

// ---------------------------------------------------------------------------
// Montaje por plataforma
// ---------------------------------------------------------------------------

#[cfg(windows)]
struct Mount;

/// En Linux los WebViews se montan con `build_gtk` dentro de un `gtk::Fixed`
/// (soporta X11 y Wayland). En Windows no hace falta contenedor: cada WebView
/// es una ventana hija del HWND de tao con `build_as_child`.
#[cfg(target_os = "linux")]
struct Mount {
    fixed: gtk::Fixed,
}

#[cfg(windows)]
fn make_mount(_window: &Window) -> Mount {
    Mount
}

#[cfg(target_os = "linux")]
fn make_mount(window: &Window) -> Mount {
    use gtk::prelude::*;
    use tao::platform::unix::WindowExtUnix;
    let fixed = gtk::Fixed::new();
    if let Some(vbox) = window.default_vbox() {
        vbox.pack_start(&fixed, true, true, 0);
    } else {
        window.gtk_window().add(&fixed);
    }
    fixed.show_all();
    Mount { fixed }
}

fn build_child<'a>(
    builder: WebViewBuilder<'a>,
    window: &'a Window,
    _mount: &'a Mount,
) -> wry::Result<WebView> {
    #[cfg(windows)]
    {
        builder.build_as_child(window)
    }
    #[cfg(target_os = "linux")]
    {
        use wry::WebViewBuilderExtUnix;
        let _ = window;
        builder.build_gtk(&_mount.fixed)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (builder, window, _mount);
        compile_error!("La PoC solo define montaje para Windows y Linux");
    }
}

// ---------------------------------------------------------------------------
// Construcción de WebViews
// ---------------------------------------------------------------------------

fn build_chrome(
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    state: &Shared,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<Rc<WebView>> {
    let size = state.borrow().size;
    let state_ipc = state.clone();
    let proxy_ipc = proxy.clone();
    let state_load = state.clone();
    let builder = WebViewBuilder::new_with_web_context(ctx)
        .with_html(include_str!("chrome.html"))
        .with_initialization_script(include_str!("chrome.js"))
        .with_bounds(chrome_bounds(size))
        .with_devtools(true)
        .with_ipc_handler(move |req| {
            enqueue(&state_ipc, &proxy_ipc, req.body());
        })
        .with_on_page_load_handler(move |ev, url| {
            if matches!(ev, PageLoadEvent::Finished) {
                let first = {
                    let mut s = state_load.borrow_mut();
                    let first = !s.chrome_loaded;
                    s.chrome_loaded = true;
                    first
                };
                if first {
                    let ms = state_load.borrow().start.elapsed().as_secs_f64() * 1000.0;
                    eprintln!("[poc] chrome listo en {:.1} ms ({})", ms, url);
                }
                update_chrome(&state_load);
            }
        });
    let wv = build_child(builder, window, mount)?;
    Ok(Rc::new(wv))
}

/// Crea la WebView de la pestaña `idx` según `spec` (inicio, fixture o URL).
/// No la asigna a `State`; eso lo hace el llamador (alta inicial o recreación).
fn create_tab_webview(
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    state: &Shared,
    proxy: &EventLoopProxy<UserEvent>,
    idx: usize,
    spec: &str,
    visible: bool,
) -> wry::Result<Rc<WebView>> {
    let size = state.borrow().size;
    let start_page = is_start_spec(spec);
    let fixture_n = fixture_index(spec);
    let remote = if start_page || fixture_n.is_some() {
        None
    } else {
        Some(normalize_url(spec))
    };
    // Título de reserva si el documento no dispara title-changed a tiempo.
    let fallback_title = if let Some(n) = fixture_n {
        format!("Fixture {n}")
    } else if start_page {
        "Inicio".into()
    } else {
        "Página".into()
    };

    let state_ipc = state.clone();
    let proxy_ipc = proxy.clone();
    let state_load = state.clone();
    let state_title = state.clone();
    let state_new_win = state.clone();
    let proxy_new_win = proxy.clone();
    let fallback_title_load = fallback_title.clone();

    let mut builder = WebViewBuilder::new_with_web_context(ctx)
        .with_bounds(content_bounds(size))
        .with_visible(visible)
        .with_focused(visible)
        .with_devtools(true)
        .with_initialization_script(CONTENT_INIT_SCRIPT)
        .with_ipc_handler(move |req| {
            enqueue(&state_ipc, &proxy_ipc, req.body());
        })
        .with_on_page_load_handler(move |ev, url| match ev {
            PageLoadEvent::Started => {
                let mut s = state_load.borrow_mut();
                if let Some(t) = s.tabs.get_mut(idx) {
                    // Solo pisar la URL almacenada si es navegación real (http/https/file);
                    // con with_html el evento llega como about:blank y hay que conservar el spec.
                    if !url.is_empty() && !url.starts_with("about:") {
                        t.url = url.clone();
                    }
                }
                let active = s.active;
                drop(s);
                if active == idx {
                    update_chrome(&state_load);
                }
            }
            PageLoadEvent::Finished => {
                let mut first_ms = None;
                {
                    let mut s = state_load.borrow_mut();
                    let start = s.start;
                    let report_first = idx == 0 && !s.first_content_reported;
                    if let Some(t) = s.tabs.get_mut(idx) {
                        if !url.is_empty() && !url.starts_with("about:") {
                            t.url = url.clone();
                        }
                        if !t.loaded {
                            t.loaded = true;
                            if report_first {
                                first_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
                            }
                        }
                        if t.title.is_empty() || t.title == "Cargando…" {
                            t.title = fallback_title_load.clone();
                        }
                    }
                    if first_ms.is_some() {
                        s.first_content_reported = true;
                    }
                }
                if let Some(ms) = first_ms {
                    eprintln!("[poc] primera carga de contenido en {:.1} ms", ms);
                }
                if state_load.borrow().active == idx {
                    update_chrome(&state_load);
                }
            }
        })
        .with_document_title_changed_handler(move |title| {
            let mut s = state_title.borrow_mut();
            if let Some(t) = s.tabs.get_mut(idx) {
                t.title = title;
            }
            drop(s);
            let active = state_title.borrow().active;
            if active == idx {
                update_chrome(&state_title);
            }
        })
        .with_new_window_req_handler(move |url, _features| {
            // target="_blank" y window.open: por ahora se abre en la pestaña activa.
            enqueue(&state_new_win, &proxy_new_win, &format!("navigate|{url}"));
            wry::NewWindowResponse::Deny
        });

    if start_page {
        builder = builder.with_html(include_str!("start.html"));
    } else if let Some(n) = fixture_n {
        builder = builder.with_html(fixture_html(n));
    } else if let Some(url) = remote {
        builder = builder.with_url(&url);
    }

    let wv = build_child(builder, window, mount)?;
    Ok(Rc::new(wv))
}

fn initial_url_for_spec(spec: &str) -> String {
    let t = spec.trim();
    if is_start_spec(t) {
        "about:start".to_string()
    } else if fixture_index(t).is_some() {
        t.to_string()
    } else {
        normalize_url(t)
    }
}

fn ensure_tab_webview(
    state: &Shared,
    idx: usize,
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let spec = {
        let s = state.borrow();
        match s.tabs.get(idx) {
            Some(t) if t.webview.is_none() => t.url.clone(),
            _ => return,
        }
    };
    let wv = create_tab_webview(window, mount, ctx, state, proxy, idx, &spec, true)
        .expect("no se pudo recrear la WebView de la pestaña");
    let mut s = state.borrow_mut();
    if let Some(t) = s.tabs.get_mut(idx) {
        t.webview = Some(wv);
        t.loaded = false;
    }
}

// ---------------------------------------------------------------------------
// Cambio de pestaña y descarte
// ---------------------------------------------------------------------------

fn switch_tab(
    state: &Shared,
    idx: usize,
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let (size, needs_create) = {
        let mut s = state.borrow_mut();
        if idx >= s.tabs.len() || idx == s.active {
            return;
        }
        let old = s.active;
        let size = s.size;
        let discard = s.discard;
        // Ocultar (y quizá descartar) la pestaña saliente.
        let old_wv = s.tabs[old].webview.take();
        if let Some(wv) = &old_wv {
            let _ = wv.set_visible(false);
        }
        if discard {
            drop(old_wv);
            eprintln!("[poc] pestaña {} descartada al ocultar (WebView liberada)", old + 1);
        } else {
            s.tabs[old].webview = old_wv;
        }
        let needs_create = s.tabs[idx].webview.is_none();
        (size, needs_create)
    };

    if needs_create {
        ensure_tab_webview(state, idx, window, mount, ctx, proxy);
        eprintln!("[poc] pestaña {} recreada (WebView nueva)", idx + 1);
    }
    {
        let mut s = state.borrow_mut();
        if s.active == idx {
            return;
        }
        if let Some(wv) = s.tabs[idx].webview.clone() {
            let _ = wv.set_bounds(content_bounds(size));
            let _ = wv.set_visible(true);
            let _ = wv.focus();
        }
        s.active = idx;
    }
    eprintln!("[poc] pestaña activa -> {}", idx + 1);
    update_chrome(state);
}

fn discard_hidden(state: &Shared) {
    let mut dropped = 0usize;
    {
        let mut s = state.borrow_mut();
        if !s.discard {
            return;
        }
        let active = s.active;
        for i in 0..s.tabs.len() {
            if i == active {
                continue;
            }
            if let Some(wv) = s.tabs[i].webview.take() {
                let _ = wv.set_visible(false);
                drop(wv);
                dropped += 1;
                eprintln!("[poc] pestaña {} descartada (WebView liberada)", i + 1);
            }
        }
    }
    if dropped > 0 {
        eprintln!("[poc] descarte inicial: {} pestañas ocultas liberadas", dropped);
    }
}

// ---------------------------------------------------------------------------
// Comandos (bucle principal)
// ---------------------------------------------------------------------------

fn process_command(
    state: &Shared,
    raw: &str,
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
) {
    let cmd = raw.trim();
    if cmd.is_empty() {
        return;
    }
    if let Some(raw_url) = cmd.strip_prefix("navigate|") {
        let url = normalize_url(raw_url);
        let active = state.borrow().active;
        if state
            .borrow()
            .tabs
            .get(active)
            .map(|t| t.webview.is_none())
            .unwrap_or(true)
        {
            ensure_tab_webview(state, active, window, mount, ctx, proxy);
        }
        let target = active_wv(state);
        if let Some(wv) = target {
            if is_start_spec(&url) {
                let _ = wv.load_html(include_str!("start.html"));
            } else {
                let _ = wv.load_url(&url);
            }
            let mut s = state.borrow_mut();
            if let Some(t) = s.tabs.get_mut(active) {
                if is_start_spec(&url) {
                    t.url = "about:start".into();
                    t.title = "Inicio".into();
                } else {
                    t.url = url.clone();
                    t.title = "Cargando…".into();
                }
            }
        }
        update_chrome(state);
        return;
    }
    match cmd {
        "back" => {
            if let Some(wv) = active_wv(state) {
                let _ = wv.go_back();
            }
        }
        "forward" => {
            if let Some(wv) = active_wv(state) {
                let _ = wv.go_forward();
            }
        }
        "reload" => {
            if let Some(wv) = active_wv(state) {
                let _ = wv.reload();
            }
        }
        "devtools" => {
            if let Some(wv) = active_wv(state) {
                wv.open_devtools();
            }
        }
        "focus-url" => {
            let chrome = state.borrow().chrome.clone();
            if let Some(chrome) = chrome {
                let _ = chrome.focus();
                let _ = chrome.evaluate_script(
                    "document.getElementById('url').focus(); document.getElementById('url').select();",
                );
            }
        }
        "focus-content" => {
            if let Some(wv) = active_wv(state) {
                let _ = wv.focus();
            }
        }
        "cycle-tab" => {
            let (active, len) = {
                let s = state.borrow();
                (s.active, s.tabs.len())
            };
            if len > 1 {
                switch_tab(state, (active + 1) % len, window, mount, ctx, proxy);
            }
        }
        other => {
            if let Some(n) = other.strip_prefix("tab|").and_then(|n| n.parse::<usize>().ok()) {
                if n < state.borrow().tabs.len() {
                    switch_tab(state, n, window, mount, ctx, proxy);
                }
            }
        }
    }
}

fn main() {
    let t0 = Instant::now();

    let mut url_arg: Option<String> = None;
    let mut autoclose_ms: Option<u64> = None;
    let mut profile_override: Option<String> = None;
    let mut tabs_arg: Option<usize> = None;
    let mut discard = false;
    let mut discard_delay_ms: u64 = 1600;
    let mut cycle_tabs = false;
    let mut cycle_ms: u64 = 650;
    let mut close_after_ms: Option<u64> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--smoke" => autoclose_ms = Some(3800),
            "--close-after-ms" => {
                close_after_ms = args.next().and_then(|v| v.parse::<u64>().ok());
            }
            "--profile" => profile_override = args.next(),
            "--tabs" => {
                tabs_arg = args.next().and_then(|v| v.parse::<usize>().ok());
            }
            "--policy" => {
                let v = args.next().unwrap_or_default();
                discard = v == "discard";
            }
            "--discard-delay-ms" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<u64>().ok()) {
                    discard_delay_ms = v;
                }
            }
            "--cycle-tabs" => cycle_tabs = true,
            "--cycle-ms" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<u64>().ok()) {
                    cycle_ms = v;
                }
            }
            s if s.starts_with("--") => {}
            s => url_arg = Some(s.to_string()),
        }
    }
    if let Ok(v) = std::env::var("WRY_POC_AUTOCLOSE_MS") {
        if let Ok(ms) = v.parse::<u64>() {
            autoclose_ms = Some(ms);
        }
    }
    if let Some(ms) = close_after_ms {
        autoclose_ms = Some(ms);
    }
    let tab2_spec = std::env::var("WRY_POC_TAB2").unwrap_or_default();

    // Specs de las pestañas: con --tabs explícito, fixtures locales por defecto;
    // sin --tabs se conserva el comportamiento anterior (2 pestañas, inicio/URL).
    let explicit_tabs = tabs_arg.is_some();
    let tab_count = tabs_arg.unwrap_or(2).clamp(1, 9);
    let mut specs: Vec<String> = Vec::new();
    if explicit_tabs {
        for i in 0..tab_count {
            let spec = if i == 0 && url_arg.is_some() {
                url_arg.clone().unwrap()
            } else {
                format!("{FIXTURE_PREFIX}{}", i + 1)
            };
            specs.push(spec);
        }
    } else {
        specs.push(url_arg.clone().unwrap_or_default());
        specs.push(tab2_spec.clone());
    }
    eprintln!(
        "[poc] modo: {} pestaña(s), política {}",
        specs.len(),
        if discard { "discard" } else { "hide" }
    );

    // Perfil / datos de usuario en carpeta temporal (cookies, caché, storage…).
    let profile_dir = profile_override
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("jupiter-wry-poc-profile"));
    let _ = std::fs::create_dir_all(&profile_dir);
    eprintln!("[poc] perfil: {}", profile_dir.display());

    let mut event_loop: EventLoop<UserEvent> =
        EventLoopBuilder::<UserEvent>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Jupiter Wry PoC")
        .with_inner_size(LogicalSize::new(1100.0, 740.0))
        .with_min_inner_size(LogicalSize::new(520.0, 360.0))
        .build(&event_loop)
        .expect("no se pudo crear la ventana nativa (tao)");

    let scale = window.scale_factor();
    let phys = window.inner_size();
    let size = LogicalSize::new(phys.width as f64 / scale, phys.height as f64 / scale);
    eprintln!("[poc] ventana creada en {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);

    // Un solo WebContext = un solo entorno WebView2 / WebKitGTK y un perfil.
    let mut ctx = WebContext::new(Some(profile_dir.clone()));
    let mount = make_mount(&window);
    let proxy = event_loop.create_proxy();

    let state: Shared = Rc::new(RefCell::new(State {
        chrome: None,
        tabs: Vec::new(),
        active: 0,
        size,
        chrome_loaded: false,
        start: t0,
        wanted_title: None,
        pending: VecDeque::new(),
        discard,
        first_content_reported: false,
    }));

    let chrome = build_chrome(&window, &mount, &mut ctx, &state, &proxy)
        .expect("falló el WebView de la barra");
    state.borrow_mut().chrome = Some(chrome);

    for (i, spec) in specs.iter().enumerate() {
        let initial_url = initial_url_for_spec(spec);
        let title = if is_start_spec(&initial_url) {
            "Inicio".to_string()
        } else if let Some(n) = fixture_index(&initial_url) {
            format!("Fixture {n}")
        } else {
            "Cargando…".to_string()
        };
        state.borrow_mut().tabs.push(Tab {
            webview: None,
            url: initial_url,
            title,
            loaded: false,
        });
        let visible = i == 0;
        let wv = create_tab_webview(&window, &mount, &mut ctx, &state, &proxy, i, spec, visible)
            .unwrap_or_else(|e| panic!("falló la pestaña {}: {e}", i + 1));
        state.borrow_mut().tabs[i].webview = Some(wv);
    }
    eprintln!(
        "[poc] ventana + barra + {} webviews creados en {:.1} ms",
        specs.len(),
        t0.elapsed().as_secs_f64() * 1000.0
    );
    update_chrome(&state);

    // Hilo temporizador: descarte inicial de pestañas ocultas y/o recorrido de pestañas.
    if autoclose_ms.is_some() && (discard || cycle_tabs) {
        let proxy_t = proxy.clone();
        std::thread::spawn(move || {
            if discard {
                std::thread::sleep(Duration::from_millis(discard_delay_ms));
                let _ = proxy_t.send_event(UserEvent::DiscardHidden);
            }
            if cycle_tabs {
                let base = if discard { discard_delay_ms + 400 } else { 700 };
                std::thread::sleep(Duration::from_millis(base));
                for i in 1..tab_count {
                    std::thread::sleep(Duration::from_millis(cycle_ms));
                    let _ = proxy_t.send_event(UserEvent::SwitchTab(i));
                }
                std::thread::sleep(Duration::from_millis(cycle_ms));
                let _ = proxy_t.send_event(UserEvent::SwitchTab(0));
            }
        });
    }
    if let Some(ms) = autoclose_ms {
        let proxy_t = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let _ = proxy_t.send_event(UserEvent::AutoClose);
        });
    }

    let mut modifiers = ModifiersState::empty();
    let state_loop = state.clone();
    let proxy_loop = proxy.clone();
    let mut ctx_loop = ctx;
    let mount_loop = mount;
    let _code = event_loop.run_return(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(ev) => match ev {
                UserEvent::AutoClose => {
                    eprintln!(
                        "[poc] autocierre a los {:.1} ms",
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                    let mut s = state_loop.borrow_mut();
                    s.chrome = None;
                    s.tabs.clear();
                    drop(s);
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::ProcessCommands => loop {
                    let cmd = state_loop.borrow_mut().pending.pop_front();
                    let Some(cmd) = cmd else { break };
                    process_command(
                        &state_loop,
                        &cmd,
                        &window,
                        &mount_loop,
                        &mut ctx_loop,
                        &proxy_loop,
                    );
                },
                UserEvent::DiscardHidden => discard_hidden(&state_loop),
                UserEvent::SwitchTab(i) => {
                    switch_tab(
                        &state_loop,
                        i,
                        &window,
                        &mount_loop,
                        &mut ctx_loop,
                        &proxy_loop,
                    );
                }
            },
            Event::MainEventsCleared => {
                let wanted = state_loop.borrow_mut().wanted_title.take();
                if let Some(title) = wanted {
                    window.set_title(&title);
                }
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    eprintln!(
                        "[poc] cierre solicitado a los {:.1} ms",
                        t0.elapsed().as_secs_f64() * 1000.0
                    );
                    let mut s = state_loop.borrow_mut();
                    s.chrome = None;
                    s.tabs.clear();
                    drop(s);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(phys) => {
                    let scale = window.scale_factor();
                    let sz = LogicalSize::new(phys.width as f64 / scale, phys.height as f64 / scale);
                    let (chrome, tabs) = {
                        let mut s = state_loop.borrow_mut();
                        s.size = sz;
                        (
                            s.chrome.clone(),
                            s.tabs.iter().filter_map(|t| t.webview.clone()).collect::<Vec<_>>(),
                        )
                    };
                    if let Some(c) = chrome {
                        let _ = c.set_bounds(chrome_bounds(sz));
                    }
                    for t in tabs {
                        let _ = t.set_bounds(content_bounds(sz));
                    }
                }
                WindowEvent::ModifiersChanged(m) => {
                    modifiers = m;
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if event.state == ElementState::Pressed {
                        let cmd: Option<String> = match event.physical_key {
                            KeyCode::F5 => Some("reload".into()),
                            KeyCode::F12 => Some("devtools".into()),
                            KeyCode::F6 => Some("focus-url".into()),
                            KeyCode::Tab if modifiers.control_key() => Some("cycle-tab".into()),
                            KeyCode::Digit1 if modifiers.control_key() => Some("tab|0".into()),
                            KeyCode::Digit2 if modifiers.control_key() => Some("tab|1".into()),
                            KeyCode::Digit3 if modifiers.control_key() => Some("tab|2".into()),
                            KeyCode::Digit4 if modifiers.control_key() => Some("tab|3".into()),
                            KeyCode::Digit5 if modifiers.control_key() => Some("tab|4".into()),
                            KeyCode::Digit6 if modifiers.control_key() => Some("tab|5".into()),
                            KeyCode::Digit7 if modifiers.control_key() => Some("tab|6".into()),
                            KeyCode::Digit8 if modifiers.control_key() => Some("tab|7".into()),
                            KeyCode::Digit9 if modifiers.control_key() => Some("tab|8".into()),
                            KeyCode::ArrowLeft if modifiers.alt_key() => Some("back".into()),
                            KeyCode::ArrowRight if modifiers.alt_key() => Some("forward".into()),
                            _ => None,
                        };
                        if let Some(cmd) = cmd {
                            enqueue(&state_loop, &proxy_loop, &cmd);
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });

    // El closure ya soltó `ctx_loop` y `mount_loop`; romper posibles ciclos Rc.
    {
        let mut s = state.borrow_mut();
        s.chrome = None;
        s.tabs.clear();
    }
    eprintln!("[poc] salida limpia a los {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
}
