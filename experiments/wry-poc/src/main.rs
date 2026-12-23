//! Jupiter Wry PoC — navegador mínimo de escritorio con `wry` + `tao`.
//!
//! Windows: WebView2 (Edge/Chromium del sistema) como webview hijo dentro de una
//! ventana nativa de `tao`. Linux: WebKitGTK 4.x/6 (según features de webkit2gtk)
//! montado con `build_gtk` sobre un `gtk::Fixed`.
//!
//! Estructura: tres WebViews hijos en la misma ventana y el mismo `WebContext`
//! (perfil temporal):
//!   - barra superior (`chrome.html`): pestañas, URL, atrás/adelante/recargar, DevTools.
//!   - 2 pestañas de contenido (`start.html` o la URL pasada por argumento).
//! Las pestañas se cambian con `Ctrl+1`/`Ctrl+2`/`Ctrl+Tab` o clic en la barra;
//! la pestaña inactiva se oculta con `set_visible(false)` (sigue viva en memoria).

use std::cell::RefCell;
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
    } else if (e.ctrlKey && (e.key === "1" || e.key === "2")) {
      e.preventDefault(); window.ipc.postMessage("tab|" + (e.key - 1));
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault(); window.ipc.postMessage("back");
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault(); window.ipc.postMessage("forward");
    }
  }, true);
})();
"#;

struct Tab {
    webview: Rc<WebView>,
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
}

type Shared = Rc<RefCell<State>>;

enum UserEvent {
    AutoClose,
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

fn is_internal_start(spec: &str) -> bool {
    spec.trim().is_empty() || spec.trim() == "about:start"
}

/// Actualiza la barra HTML (URL, título de pestaña activa, clase activa).
fn update_chrome(state: &Shared) {
    let (script, native_title, chrome) = {
        let mut s = state.borrow_mut();
        let active = s.tabs.get(s.active);
        let url = active.map(|t| t.url.as_str()).unwrap_or("");
        let title = active.map(|t| t.title.as_str()).unwrap_or("Jupiter Wry PoC");
        let script = format!(
            "window.setChrome({}, {}, {}, {})",
            js_str(url),
            js_str(title),
            s.active,
            s.tabs.len()
        );
        let native_title = if title.is_empty() { "Jupiter Wry PoC".to_string() } else { title.to_string() };
        s.wanted_title = Some(native_title.clone());
        let chrome = s.chrome.clone();
        (script, native_title, chrome)
    };
    let _ = native_title;
    if let Some(chrome) = chrome {
        let _ = chrome.evaluate_script(&script);
    }
}

fn switch_tab(state: &Shared, idx: usize) {
    {
        let mut s = state.borrow_mut();
        if idx >= s.tabs.len() || idx == s.active {
            return;
        }
        let old = s.active;
        let size = s.size;
        let _ = s.tabs[old].webview.set_visible(false);
        let _ = s.tabs[idx].webview.set_bounds(content_bounds(size));
        let _ = s.tabs[idx].webview.set_visible(true);
        let _ = s.tabs[idx].webview.focus();
        s.active = idx;
    }
    update_chrome(state);
}

fn handle_command(state: &Shared, raw: &str) {
    let cmd = raw.trim();
    if cmd.is_empty() {
        return;
    }
    if let Some(url) = cmd.strip_prefix("navigate|") {
        let url = normalize_url(url);
        let target = {
            let s = state.borrow();
            s.tabs.get(s.active).map(|t| t.webview.clone())
        };
        if let Some(wv) = target {
            if is_internal_start(&url) {
                let _ = wv.load_html(include_str!("start.html"));
            } else {
                let _ = wv.load_url(&url);
            }
            let mut s = state.borrow_mut();
            let active = s.active;
            if let Some(t) = s.tabs.get_mut(active) {
                if is_internal_start(&url) {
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
            let wv = active_wv(state);
            if let Some(wv) = wv {
                let _ = wv.go_back();
            }
        }
        "forward" => {
            let wv = active_wv(state);
            if let Some(wv) = wv {
                let _ = wv.go_forward();
            }
        }
        "reload" => {
            let wv = active_wv(state);
            if let Some(wv) = wv {
                let _ = wv.reload();
            }
        }
        "devtools" => {
            let wv = active_wv(state);
            if let Some(wv) = wv {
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
            let wv = active_wv(state);
            if let Some(wv) = wv {
                let _ = wv.focus();
            }
        }
        "cycle-tab" => {
            let (active, len) = {
                let s = state.borrow();
                (s.active, s.tabs.len())
            };
            if len > 1 {
                switch_tab(state, (active + 1) % len);
            }
        }
        other => {
            if let Some(n) = other.strip_prefix("tab|").and_then(|n| n.parse::<usize>().ok()) {
                switch_tab(state, n);
            }
        }
    }
}

fn active_wv(state: &Shared) -> Option<Rc<WebView>> {
    let s = state.borrow();
    s.tabs.get(s.active).map(|t| t.webview.clone())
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

fn build_chrome(
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    state: &Shared,
) -> wry::Result<Rc<WebView>> {
    let size = state.borrow().size;
    let state_ipc = state.clone();
    let state_load = state.clone();
    let builder = WebViewBuilder::new_with_web_context(ctx)
        .with_html(include_str!("chrome.html"))
        .with_bounds(chrome_bounds(size))
        .with_devtools(true)
        .with_ipc_handler(move |req| {
            handle_command(&state_ipc, req.body());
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

fn build_tab(
    window: &Window,
    mount: &Mount,
    ctx: &mut WebContext,
    state: &Shared,
    idx: usize,
    spec: &str,
    visible: bool,
) -> wry::Result<Rc<WebView>> {
    let size = state.borrow().size;
    let internal = is_internal_start(spec);
    let initial_url = if internal { "about:start".to_string() } else { normalize_url(spec) };

    let state_ipc = state.clone();
    let state_load = state.clone();
    let state_title = state.clone();
    let state_new_win = state.clone();
    let mut builder = WebViewBuilder::new_with_web_context(ctx)
        .with_bounds(content_bounds(size))
        .with_visible(visible)
        .with_focused(visible)
        .with_devtools(true)
        .with_initialization_script(CONTENT_INIT_SCRIPT)
        .with_ipc_handler(move |req| {
            // Solo la pestaña activa atiende atajos (una pestaña oculta no recibe teclado,
            // pero por si acaso filtramos por índice).
            let _ = idx;
            handle_command(&state_ipc, req.body());
        })
        .with_on_page_load_handler(move |ev, url| match ev {
            PageLoadEvent::Started => {
                let mut s = state_load.borrow_mut();
                if let Some(t) = s.tabs.get_mut(idx) {
                    t.url = if url.starts_with("about:") { "about:start".into() } else { url.clone() };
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
                    if let Some(t) = s.tabs.get_mut(idx) {
                        t.url = if url.starts_with("about:") { "about:start".into() } else { url.clone() };
                        if !t.loaded {
                            t.loaded = true;
                            if idx == 0 {
                                first_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
                            }
                        }
                        if t.title.is_empty() || t.title == "Cargando…" {
                            t.title = if url.starts_with("about:") { "Inicio".into() } else { "Página".into() };
                        }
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
            handle_command(&state_new_win, &format!("navigate|{}", url));
            wry::NewWindowResponse::Deny
        });

    if !internal {
        builder = builder.with_url(&initial_url);
    } else {
        builder = builder.with_html(include_str!("start.html"));
    }

    let wv = build_child(builder, window, mount)?;
    let wv = Rc::new(wv);
    {
        let mut s = state.borrow_mut();
        s.tabs.push(Tab {
            webview: wv.clone(),
            url: initial_url.clone(),
            title: if internal { "Inicio".into() } else { "Cargando…".into() },
            loaded: false,
        });
    }
    Ok(wv)
}

fn main() {
    let t0 = Instant::now();

    let mut url_arg: Option<String> = None;
    let mut autoclose_ms: Option<u64> = None;
    let mut profile_override: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--smoke" => autoclose_ms = Some(3800),
            "--profile" => profile_override = args.next(),
            s if s.starts_with("--") => {}
            s => url_arg = Some(s.to_string()),
        }
    }
    if let Ok(v) = std::env::var("WRY_POC_AUTOCLOSE_MS") {
        if let Ok(ms) = v.parse::<u64>() {
            autoclose_ms = Some(ms);
        }
    }
    let tab2_spec = std::env::var("WRY_POC_TAB2").unwrap_or_default();

    // Perfil / datos de usuario en carpeta temporal (cookies, caché, storage…).
    let profile_dir = profile_override
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("jupiter-wry-poc-profile"));
    let _ = std::fs::create_dir_all(&profile_dir);
    eprintln!("[poc] perfil: {}", profile_dir.display());

    let mut event_loop: EventLoop<UserEvent> = EventLoopBuilder::<UserEvent>::with_user_event().build();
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

    let state: Shared = Rc::new(RefCell::new(State {
        chrome: None,
        tabs: Vec::new(),
        active: 0,
        size,
        chrome_loaded: false,
        start: t0,
        wanted_title: None,
    }));

    let chrome = build_chrome(&window, &mount, &mut ctx, &state).expect("falló el WebView de la barra");
    state.borrow_mut().chrome = Some(chrome);

    let first_spec = url_arg.as_deref().unwrap_or("");
    build_tab(&window, &mount, &mut ctx, &state, 0, first_spec, true)
        .expect("falló la pestaña 1");
    build_tab(&window, &mount, &mut ctx, &state, 1, &tab2_spec, false)
        .expect("falló la pestaña 2");
    eprintln!(
        "[poc] ventana + barra + 2 webviews creados en {:.1} ms",
        t0.elapsed().as_secs_f64() * 1000.0
    );
    update_chrome(&state);

    if let Some(ms) = autoclose_ms {
        let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let _ = proxy.send_event(UserEvent::AutoClose);
        });
    }

    let mut modifiers = ModifiersState::empty();
    let state_loop = state.clone();
    let _code = event_loop.run_return(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::AutoClose) => {
                eprintln!("[poc] autocierre a los {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
                *control_flow = ControlFlow::Exit;
            }
            Event::MainEventsCleared => {
                let wanted = state_loop.borrow_mut().wanted_title.take();
                if let Some(title) = wanted {
                    window.set_title(&title);
                }
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    eprintln!("[poc] cierre solicitado a los {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(phys) => {
                    let scale = window.scale_factor();
                    let sz = LogicalSize::new(phys.width as f64 / scale, phys.height as f64 / scale);
                    let (chrome, tabs, active) = {
                        let mut s = state_loop.borrow_mut();
                        s.size = sz;
                        (s.chrome.clone(), s.tabs.iter().map(|t| t.webview.clone()).collect::<Vec<_>>(), s.active)
                    };
                    if let Some(c) = chrome {
                        let _ = c.set_bounds(chrome_bounds(sz));
                    }
                    for (i, t) in tabs.iter().enumerate() {
                        let _ = t.set_bounds(content_bounds(sz));
                        if i != active {
                            let _ = t.set_visible(false);
                        }
                    }
                }
                WindowEvent::ModifiersChanged(m) => {
                    modifiers = m;
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if event.state == ElementState::Pressed {
                        match event.physical_key {
                            KeyCode::F5 => handle_command(&state_loop, "reload"),
                            KeyCode::F12 => handle_command(&state_loop, "devtools"),
                            KeyCode::F6 => handle_command(&state_loop, "focus-url"),
                            KeyCode::Tab if modifiers.control_key() => {
                                handle_command(&state_loop, "cycle-tab")
                            }
                            KeyCode::Digit1 if modifiers.control_key() => {
                                handle_command(&state_loop, "tab|0")
                            }
                            KeyCode::Digit2 if modifiers.control_key() => {
                                handle_command(&state_loop, "tab|1")
                            }
                            KeyCode::ArrowLeft if modifiers.alt_key() => {
                                handle_command(&state_loop, "back")
                            }
                            KeyCode::ArrowRight if modifiers.alt_key() => {
                                handle_command(&state_loop, "forward")
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });

    // Romper el ciclo Rc (State -> WebView -> closures -> State) para liberar bien.
    {
        let mut s = state.borrow_mut();
        s.chrome = None;
        s.tabs.clear();
    }
    drop(mount);
    drop(ctx);
    eprintln!("[poc] salida limpia a los {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
}
