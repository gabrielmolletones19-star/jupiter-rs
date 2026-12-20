//! Shell experimental S1 (Jupiter Rust, hito S1) sobre Servo 0.9.0 embebido.
//!
//! Evoluciona el shell mínimo S0 con:
//! - varias pestañas vivas: varias `WebView` que comparten la misma
//!   `WindowRenderingContext`; solo la activa está visible (`show`/`hide`) y recibe
//!   entrada (`set_focused`, `notify_input_event`);
//! - navegación real por pestaña: `load`, `reload`, `go_back`/`go_forward`,
//!   `can_go_back`/`can_go_forward`, historial notificado por `WebViewDelegate`;
//! - barra de dirección mínima en modo overlay visible: Ctrl+L abre una `WebView`
//!   interna `data:` con un `<input>` real; Enter/Escape se comunican al embedder
//!   mediante `document.title` (`S1_ADDR_SUBMIT ...` / `S1_ADDR_CANCEL`);
//! - atajos de teclado de navegador (Ctrl+L/T/W/Tab/1-9/R/Q, Alt+Izq/Der, F5,
//!   y F9/F10 como sondas de depuración para las pruebas);
//! - páginas internas `data:` (nueva pestaña y overlay de dirección);
//! - `--tabs N` para abrir N pestañas iniciales con la URL dada;
//! - cierre limpio rompiendo los ciclos `AppState <-> WebViewDelegate` en
//!   `ApplicationHandler::exiting` (pestañas, overlay y popups pendientes).

use std::cell::{Cell, RefCell};
use std::env;
use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use euclid::Scale;
use servo::{
    Code, ConsoleLogLevel, CreateNewWebViewRequest, DevicePoint, EventLoopWaker, ImeEvent,
    InputEvent, JSValue, JavaScriptEvaluationError, Key, KeyState, KeyboardEvent, LoadStatus,
    Location, Modifiers, MouseButton as ServoMouseButton, MouseButtonAction, MouseButtonEvent,
    MouseMoveEvent, NamedKey as ServoNamedKey, Opts, Preferences, RenderingContext, Servo,
    ServoBuilder, WebView, WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode,
    WindowRenderingContext,
};
use url::Url;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{
    ElementState, KeyEvent as WinitKeyEvent, MouseButton as WinitMouseButton, MouseScrollDelta,
    WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{
    Key as WinitKey, KeyCode, ModifiersState, NamedKey as WinitNamedKey, PhysicalKey,
};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

fn emit(line: impl AsRef<str>) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{}", line.as_ref());
    let _ = lock.flush();
}

fn abbrev_url(url: &Url) -> String {
    let raw = url.as_str();
    if raw.len() > 140 {
        let prefix: String = raw.chars().take(120).collect();
        format!("{prefix}...len={}", raw.len())
    } else {
        raw.to_owned()
    }
}

fn html_escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 16);
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Construye una URL `data:text/html;charset=utf-8,...` con percent-encoding
/// completo (solo quedan literales los caracteres no reservados).
fn data_html_url(html: &str) -> Url {
    let mut out = String::from("data:text/html;charset=utf-8,");
    for byte in html.as_bytes() {
        let b = *byte;
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Url::parse(&out).expect("data URL interna siempre válida")
}

const NEWTAB_HTML: &str = r##"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>Nueva pestaña S1</title>
<style>
  html, body { margin: 0; padding: 0; background: #f4f5f7; color: #202124;
    font-family: sans-serif; }
  main { max-width: 760px; margin: 64px auto; padding: 0 24px; }
  h1 { font-size: 28px; margin: 0 0 12px; }
  p { font-size: 16px; line-height: 1.5; }
  code { background: #e7e8eb; padding: 2px 5px; border-radius: 3px; }
  #info { background: #fff; border: 1px solid #d5d7db; padding: 12px;
    font-family: monospace; white-space: pre-wrap; }
</style>
</head>
<body>
<main>
  <h1>Nueva pestaña · Jupiter Servo S1</h1>
  <p>Página interna <code>data:</code> del laboratorio. Pulsa <code>Ctrl+L</code>
     para escribir una URL o ruta local, <code>Ctrl+T</code> para otra pestaña,
     <code>Ctrl+W</code> para cerrarla y <code>Ctrl+Tab</code> para cambiar.</p>
  <pre id="info">Página interna data: cargada.</pre>
</main>
<script>
window.__s1Page = 'newtab';
window.__s1Clicks = 0;
document.getElementById('info').textContent =
  'url=' + location.href.slice(0, 64) + ' page=' + window.__s1Page;
</script>
</body>
</html>
"##;

fn newtab_url() -> Url {
    data_html_url(NEWTAB_HTML)
}

fn address_overlay_url(current: &str) -> Url {
    // Las URLs data: internas son muy largas: mostrarlas en el <input> haría
    // que el campo nazca con miles de caracteres. En ese caso se deja vacío
    // con un placeholder informativo; las URLs normales se prefijan enteras.
    let (initial, placeholder) = if current.chars().count() > 200 {
        let prefix: String = current.chars().take(80).collect();
        (String::new(), format!("{prefix}... (data: interna)"))
    } else {
        (current.to_owned(), String::new())
    };
    let escaped = html_escape_attr(&initial);
    let escaped_ph = html_escape_attr(&placeholder);
    let html = format!(
        r##"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>S1_ADDR_BAR</title>
<style>
  html, body {{ margin: 0; padding: 0; background: #202124; color: #e8eaed;
    font-family: sans-serif; }}
  #bar {{ display: flex; align-items: center; gap: 10px; padding: 14px 16px;
    background: #303134; border-bottom: 1px solid #5f6368; }}
  #label {{ font-size: 14px; color: #9aa0a6; white-space: nowrap; }}
  #addr {{ flex: 1; font-size: 18px; padding: 8px 10px; border-radius: 6px;
    border: 2px solid #8ab4f8; background: #202124; color: #e8eaed; }}
  #hint {{ padding: 28px 18px; font-size: 15px; line-height: 1.5; color: #bdc1c6; }}
</style>
</head>
<body>
<div id="bar">
  <span id="label">Dirección</span>
  <input id="addr" type="text" value="{escaped}" placeholder="{escaped_ph}"
         autofocus autocomplete="off" spellcheck="false">
</div>
<div id="hint">Modo dirección · Enter navega · Escape cancela.<br>
Escribe una URL (http://, https://, file://, data:) o una ruta local.</div>
<script>
(function () {{
  var a = document.getElementById('addr');
  function focusInput() {{
    try {{ a.focus(); a.select(); }} catch (e) {{}}
  }}
  focusInput();
  window.addEventListener('load', focusInput);
  a.addEventListener('focus', function () {{
    try {{ a.select(); }} catch (e) {{}}
  }});
  a.addEventListener('keydown', function (e) {{
    var enter = (e.key === 'Enter') || (e.keyCode === 13);
    var escape = (e.key === 'Escape') || (e.key === 'Esc') || (e.keyCode === 27);
    if (enter) {{
      e.preventDefault();
      document.title = 'S1_ADDR_SUBMIT ' + a.value;
    }} else if (escape) {{
      e.preventDefault();
      document.title = 'S1_ADDR_CANCEL';
    }}
  }});
}})();
</script>
</body>
</html>
"##
    );
    data_html_url(&html)
}

#[derive(Clone, Debug)]
struct Config {
    url: Url,
    width: u32,
    height: u32,
    tabs: u32,
    multiprocess: bool,
    exit_after_secs: Option<u64>,
    post_load_js: Option<String>,
}

fn print_usage(program: &str) {
    eprintln!(
        "Uso: {program} [OPCIONES] <url-o-ruta>\n\
         \n\
         Opciones:\n\
           --width N                 Ancho de ventana en píxeles físicos (defecto 1024)\n\
           --height N                Alto de ventana en píxeles físicos (defecto 768)\n\
           --tabs N                  Abre N pestañas iniciales con la URL (defecto 1)\n\
           --multiprocess            Activa Opts.multiprocess (proceso de contenido aparte)\n\
           --exit-after-seconds N    Cierra la ventana automáticamente a los N segundos\n\
           --post-load-js SCRIPT     Evalúa SCRIPT al primer Complete de la pestaña activa\n\
           --help                    Muestra esta ayuda\n\
         \n\
         Atajos (con foco en la ventana):\n\
           Ctrl+L dirección   Ctrl+T nueva pestaña   Ctrl+W cerrar pestaña\n\
           Ctrl+Tab / Ctrl+Shift+Tab cambiar pestaña   Ctrl+1..9 ir a pestaña\n\
           Alt+Izquierda atrás   Alt+Derecha adelante   Ctrl+R / F5 recargar\n\
           Ctrl+Q salir   F9 snapshot JS de la pestaña activa   F10 volcar estado"
    );
}

fn parse_args() -> Result<Config, String> {
    let program = env::args().next().unwrap_or_else(|| "servo-s1-shell".to_owned());
    let mut url_arg: Option<String> = None;
    let mut width = 1024u32;
    let mut height = 768u32;
    let mut tabs = 1u32;
    let mut multiprocess = false;
    let mut exit_after_secs = None;
    let mut post_load_js = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage(&program);
                std::process::exit(0);
            }
            "--width" => {
                width = args
                    .next()
                    .ok_or_else(|| "falta valor para --width".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --width".to_owned())?;
            }
            "--height" => {
                height = args
                    .next()
                    .ok_or_else(|| "falta valor para --height".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --height".to_owned())?;
            }
            "--tabs" => {
                tabs = args
                    .next()
                    .ok_or_else(|| "falta valor para --tabs".to_owned())?
                    .parse()
                    .map_err(|_| "valor inválido para --tabs".to_owned())?;
            }
            "--multiprocess" => multiprocess = true,
            "--exit-after-seconds" => {
                exit_after_secs = Some(
                    args.next()
                        .ok_or_else(|| "falta valor para --exit-after-seconds".to_owned())?
                        .parse()
                        .map_err(|_| "valor inválido para --exit-after-seconds".to_owned())?,
                );
            }
            "--post-load-js" => {
                post_load_js = Some(
                    args.next()
                        .ok_or_else(|| "falta valor para --post-load-js".to_owned())?,
                );
            }
            other if other.starts_with("--") => {
                return Err(format!("opción desconocida: {other}"));
            }
            other => {
                if url_arg.is_some() {
                    return Err(format!("argumento de URL duplicado: {other}"));
                }
                url_arg = Some(other.to_owned());
            }
        }
    }

    if width == 0 || height == 0 {
        return Err("--width y --height deben ser > 0".to_owned());
    }
    if tabs == 0 {
        return Err("--tabs debe ser >= 1".to_owned());
    }

    let raw = url_arg.ok_or_else(|| "falta <url-o-ruta> (usa --help)".to_owned())?;
    let url = if raw.contains("://") || raw.starts_with("data:") || raw.starts_with("about:") {
        Url::parse(&raw).map_err(|err| format!("URL inválida '{raw}': {err}"))?
    } else {
        let path = PathBuf::from(&raw);
        let absolute = if path.is_absolute() {
            path
        } else {
            env::current_dir()
                .map_err(|err| format!("no se pudo leer cwd: {err}"))?
                .join(path)
        };
        let canonical = absolute.canonicalize().unwrap_or(absolute);
        Url::from_file_path(&canonical)
            .map_err(|_| format!("ruta local inválida: {}", canonical.display()))?
    };

    Ok(Config {
        url,
        width,
        height,
        tabs,
        multiprocess,
        exit_after_secs,
        post_load_js,
    })
}

fn resolve_address_input(raw: &str) -> Result<Url, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("dirección vacía".to_owned());
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("data:")
        || lower.starts_with("about:")
        || lower.starts_with("jupiter:")
        || text.contains("://")
    {
        return Url::parse(text).map_err(|err| format!("URL inválida: {err}"));
    }

    let expanded = if let Some(rest) = text.strip_prefix("~/") {
        env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"))
            .join(rest)
    } else {
        PathBuf::from(text)
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        env::current_dir()
            .map_err(|err| format!("no se pudo leer cwd: {err}"))?
            .join(expanded)
    };
    let canonical = absolute.canonicalize().unwrap_or(absolute);
    Url::from_file_path(&canonical)
        .map_err(|_| format!("no es URL ni ruta local válida: {text}"))
}

#[derive(Clone, Debug)]
enum UserEvent {
    Wake,
    Exit,
    PostLoad { tab_id: u32 },
    AddrSubmit(String),
    AddrCancel,
    AdoptPendingTabs,
}

struct Waker(EventLoopProxy<UserEvent>);

impl Waker {
    fn new(event_loop: &EventLoop<UserEvent>) -> Self {
        Self(event_loop.create_proxy())
    }
}

impl servo::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(Self(self.0.clone()))
    }

    fn wake(&self) {
        // Durante el apagado de Servo puede llegar un wake con el event loop ya
        // cerrado; es esperado.
        let _ = self.0.send_event(UserEvent::Wake);
    }
}

struct Tab {
    id: u32,
    webview: WebView,
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    tabs: RefCell<Vec<Tab>>,
    active: Cell<Option<usize>>,
    address: RefCell<Option<WebView>>,
    pending_tabs: RefCell<Vec<WebView>>,
    next_tab_id: Cell<u32>,
    pointer: Cell<DevicePoint>,
    modifiers: Cell<Modifiers>,
    config: Config,
    proxy: EventLoopProxy<UserEvent>,
    post_load_done: Cell<bool>,
}

impl AppState {
    fn tab_id(&self, webview: &WebView) -> Option<u32> {
        self.tabs
            .borrow()
            .iter()
            .find(|tab| &tab.webview == webview)
            .map(|tab| tab.id)
    }

    fn is_address_webview(&self, webview: &WebView) -> bool {
        self.address
            .borrow()
            .as_ref()
            .is_some_and(|overlay| overlay == webview)
    }

    fn webview_tag(&self, webview: &WebView) -> String {
        if self.is_address_webview(webview) {
            "addr".to_owned()
        } else if let Some(id) = self.tab_id(webview) {
            id.to_string()
        } else {
            "?".to_owned()
        }
    }

    fn active_tab(&self) -> Option<(u32, usize, WebView)> {
        let index = self.active.get()?;
        let tabs = self.tabs.borrow();
        tabs.get(index)
            .map(|tab| (tab.id, index, tab.webview.clone()))
    }

    fn visible_webview(&self) -> Option<WebView> {
        if let Some(overlay) = self.address.borrow().as_ref() {
            return Some(overlay.clone());
        }
        self.active_tab().map(|(_, _, webview)| webview)
    }

    fn address_open(&self) -> bool {
        self.address.borrow().is_some()
    }

    fn alloc_tab_id(&self) -> u32 {
        let id = self.next_tab_id.get() + 1;
        self.next_tab_id.set(id);
        id
    }

    fn activate_index(self: &Rc<Self>, index: usize, reason: &str) {
        let old_active = self.active.get();
        let target = {
            let tabs = self.tabs.borrow();
            tabs.get(index).map(|tab| (tab.id, tab.webview.clone()))
        };
        let Some((target_id, target_webview)) = target else {
            emit(format!("S1_WARN activate_index fuera de rango index={index}"));
            return;
        };
        if old_active == Some(index) {
            return;
        }
        let old = old_active.and_then(|old_idx| {
            let tabs = self.tabs.borrow();
            tabs.get(old_idx)
                .map(|tab| (tab.id, tab.webview.clone()))
        });
        if let Some((_, old_webview)) = &old {
            old_webview.hide();
            old_webview.set_focused(false);
        }
        self.active.set(Some(index));
        target_webview.show();
        target_webview.set_focused(true);
        let from = old
            .map(|(id, _)| id.to_string())
            .unwrap_or_else(|| "none".to_owned());
        emit(format!(
            "S1_EVENT tab_switch from={from} to={target_id} index={index} reason={reason}"
        ));
        self.window.request_redraw();
    }

    fn push_existing_tab(
        self: &Rc<Self>,
        webview: WebView,
        activate: bool,
        reason: &str,
        requested_url: Option<String>,
    ) {
        let id = self.alloc_tab_id();
        webview.resize(self.window.inner_size());
        let url = requested_url
            .or_else(|| webview.url().map(|u| abbrev_url(&u)))
            .unwrap_or_default();
        let index = {
            let mut tabs = self.tabs.borrow_mut();
            let index = tabs.len();
            tabs.push(Tab {
                id,
                webview: webview.clone(),
            });
            index
        };
        emit(format!(
            "S1_EVENT tab_new id={id} index={index} url={url} reason={reason}"
        ));
        if activate {
            self.activate_index(index, reason);
        } else {
            webview.hide();
            webview.set_focused(false);
        }
    }

    fn create_tab(self: &Rc<Self>, url: Url, activate: bool, reason: &str) {
        let hidpi = Scale::new(self.window.scale_factor() as f32);
        let url_for_log = abbrev_url(&url);
        let webview = WebViewBuilder::new(&self.servo, self.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(hidpi)
            .delegate(self.clone())
            .build();
        self.push_existing_tab(webview, activate, reason, Some(url_for_log));
    }

    fn next_tab(self: &Rc<Self>, delta: isize, reason: &str) {
        let len = self.tabs.borrow().len();
        if len <= 1 {
            emit(format!(
                "S1_EVENT tab_noop reason={reason} tabs={len}"
            ));
            return;
        }
        let Some(current) = self.active.get() else {
            return;
        };
        let next = ((current as isize + delta).rem_euclid(len as isize)) as usize;
        self.activate_index(next, reason);
    }

    fn select_tab(self: &Rc<Self>, index: usize, reason: &str) {
        let len = self.tabs.borrow().len();
        if index >= len {
            emit(format!(
                "S1_EVENT tab_noop reason={reason} requested={index} tabs={len}"
            ));
            return;
        }
        self.activate_index(index, reason);
    }

    fn close_active_tab(self: &Rc<Self>, reason: &str) {
        let Some(old_index) = self.active.get() else {
            return;
        };
        let removed = {
            let mut tabs = self.tabs.borrow_mut();
            if old_index >= tabs.len() {
                return;
            }
            let tab = tabs.remove(old_index);
            let remaining = tabs.len();
            (tab, remaining)
        };
        let (closed_tab, remaining) = removed;
        let closed_id = closed_tab.id;
        emit(format!(
            "S1_EVENT tab_close id={closed_id} remaining={remaining} reason={reason}"
        ));
        // Soltar la WebView cerrada (CloseWebView + remove_webview en Drop).
        drop(closed_tab);
        self.active.set(None);
        if remaining == 0 {
            emit("S1_EVENT tabs_empty exit=true");
            let _ = self.proxy.send_event(UserEvent::Exit);
            return;
        }
        let next_index = if old_index >= remaining {
            remaining - 1
        } else {
            old_index
        };
        self.activate_index(next_index, "close_tab");
    }

    fn reload_active(self: &Rc<Self>) {
        let Some((id, _, webview)) = self.active_tab() else {
            return;
        };
        let url = webview.url().map(|u| abbrev_url(&u)).unwrap_or_default();
        emit(format!("S1_EVENT reload tab={id} url={url}"));
        webview.reload();
        self.servo.spin_event_loop();
    }

    fn navigate_history(self: &Rc<Self>, forward: bool) {
        let Some((id, _, webview)) = self.active_tab() else {
            return;
        };
        let direction = if forward { "forward" } else { "back" };
        let can = if forward {
            webview.can_go_forward()
        } else {
            webview.can_go_back()
        };
        if can {
            if forward {
                let _ = webview.go_forward(1);
            } else {
                let _ = webview.go_back(1);
            }
        }
        emit(format!(
            "S1_EVENT nav direction={direction} tab={id} ok={can} can_back={} can_forward={}",
            webview.can_go_back(),
            webview.can_go_forward()
        ));
        self.servo.spin_event_loop();
    }

    fn enter_address_mode(self: &Rc<Self>) {
        if self.address_open() {
            return;
        }
        let Some((tab_id, _, active_webview)) = self.active_tab() else {
            return;
        };
        let current = active_webview
            .url()
            .map(|u| u.to_string())
            .unwrap_or_default();
        let url = address_overlay_url(&current);
        let hidpi = Scale::new(self.window.scale_factor() as f32);
        let overlay = WebViewBuilder::new(&self.servo, self.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(hidpi)
            .delegate(self.clone())
            .build();
        overlay.resize(self.window.inner_size());
        active_webview.hide();
        active_webview.set_focused(false);
        overlay.show();
        overlay.set_focused(true);
        *self.address.borrow_mut() = Some(overlay);
        emit(format!(
            "S1_EVENT addr_open tab={tab_id} current={}",
            abbrev_url(
                &Url::parse(&current).unwrap_or_else(|_| Url::parse("about:blank").unwrap())
            )
        ));
        self.window.request_redraw();
    }

    fn close_address_overlay(&self) -> Option<(u32, usize, WebView)> {
        let overlay = self.address.borrow_mut().take();
        drop(overlay);
        let active = self.active_tab();
        if let Some((_, _, webview)) = &active {
            webview.show();
            webview.set_focused(true);
        }
        self.window.request_redraw();
        active
    }

    fn cancel_address_mode(&self) {
        if !self.address_open() {
            return;
        }
        let active = self.close_address_overlay();
        let tab = active.map(|(id, _, _)| id.to_string()).unwrap_or_default();
        emit(format!("S1_EVENT addr_cancel tab={tab}"));
        self.servo.spin_event_loop();
    }

    fn submit_address(&self, raw: &str) {
        if !self.address_open() {
            return;
        }
        let active = self.close_address_overlay();
        let Some((tab_id, _, webview)) = active else {
            emit("S1_WARN addr_submit sin pestaña activa");
            return;
        };
        match resolve_address_input(raw) {
            Ok(url) => {
                emit(format!(
                    "S1_EVENT addr_submit tab={tab_id} url={}",
                    abbrev_url(&url)
                ));
                webview.load(url);
            }
            Err(error) => {
                emit(format!(
                    "S1_EVENT addr_error tab={tab_id} input={} error={}",
                    json_escape(raw),
                    json_escape(&error)
                ));
            }
        }
        self.servo.spin_event_loop();
    }

    fn snapshot_active(self: &Rc<Self>) {
        const SNAPSHOT_JS: &str = "(function(){var q=document.getElementById('q'),b=document.getElementById('btn');var qr=q?q.getBoundingClientRect():null,br=b?b.getBoundingClientRect():null;return JSON.stringify({title:document.title,url:location.href,page:window.__s1Page||'',scrollY:Math.round(window.scrollY),input:q?q.value:'',clicks:window.__s1Clicks||0,qCenter:qr?{x:Math.round(qr.x+qr.width/2),y:Math.round(qr.y+qr.height/2)}:null,btnCenter:br?{x:Math.round(br.x+br.width/2),y:Math.round(br.y+br.height/2)}:null});})()";
        let Some((tab_id, _, webview)) = self.active_tab() else {
            emit("S1_WARN snapshot sin pestaña activa");
            return;
        };
        webview.evaluate_javascript(SNAPSHOT_JS, move |result| {
            emit(format!(
                "S1_EVAL tab={tab_id} snapshot {}",
                format_js_result(&result)
            ));
        });
    }

    fn emit_state(&self) {
        let active_index = self.active.get();
        let tabs = self.tabs.borrow();
        let mut items = Vec::new();
        let mut active_id = "null".to_owned();
        for (index, tab) in tabs.iter().enumerate() {
            let url = tab
                .webview
                .url()
                .map(|u| abbrev_url(&u))
                .unwrap_or_default();
            let title = tab.webview.page_title().unwrap_or_default();
            let load = format!("{:?}", tab.webview.load_status());
            let is_active = active_index == Some(index);
            if is_active {
                active_id = tab.id.to_string();
            }
            items.push(format!(
                "{{\"id\":{},\"index\":{},\"active\":{},\"url\":\"{}\",\"title\":\"{}\",\"load\":\"{}\",\"can_back\":{},\"can_forward\":{}}}",
                tab.id,
                index,
                is_active,
                json_escape(&url),
                json_escape(&title),
                json_escape(&load),
                tab.webview.can_go_back(),
                tab.webview.can_go_forward()
            ));
        }
        emit(format!(
            "S1_STATE {{\"address_active\":{},\"active_id\":{},\"tab_count\":{},\"tabs\":[{}]}}",
            self.address_open(),
            active_id,
            tabs.len(),
            items.join(",")
        ));
    }

    fn forward_key(&self, event: &WinitKeyEvent) {
        let key = match &event.logical_key {
            WinitKey::Character(text) => Some(Key::Character(text.to_string())),
            WinitKey::Named(WinitNamedKey::Space) => Some(Key::Character(" ".to_owned())),
            WinitKey::Named(named) => map_named_key(*named).map(Key::Named),
            _ => None,
        };
        let key_state = match event.state {
            ElementState::Pressed => KeyState::Down,
            ElementState::Released => KeyState::Up,
        };
        let Some(key) = key else {
            return;
        };
        let Some(webview) = self.visible_webview() else {
            return;
        };
        webview.notify_input_event(InputEvent::Keyboard(KeyboardEvent::new_without_event(
            key_state,
            key,
            Code::Unidentified,
            Location::Standard,
            self.modifiers.get(),
            event.repeat,
            false,
        )));
    }

    fn handle_shortcut(self: &Rc<Self>, event: &WinitKeyEvent) -> bool {
        if event.state != ElementState::Pressed {
            return false;
        }
        let mods = self.modifiers.get();
        let ctrl = mods.contains(Modifiers::CONTROL);
        let alt = mods.contains(Modifiers::ALT);
        let shift = mods.contains(Modifiers::SHIFT);
        let physical = event.physical_key;
        let logical = &event.logical_key;

        if ctrl && !alt {
            match physical {
                PhysicalKey::Code(KeyCode::KeyL) => {
                    emit("S1_EVENT shortcut key=ctrl+l".to_owned());
                    self.enter_address_mode();
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyT) => {
                    emit("S1_EVENT shortcut key=ctrl+t".to_owned());
                    self.create_tab(newtab_url(), true, "ctrl_t");
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyW) => {
                    emit("S1_EVENT shortcut key=ctrl+w".to_owned());
                    self.close_active_tab("ctrl_w");
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyR) => {
                    emit("S1_EVENT shortcut key=ctrl+r".to_owned());
                    self.reload_active();
                    return true;
                }
                PhysicalKey::Code(KeyCode::KeyQ) => {
                    emit("S1_EVENT shortcut key=ctrl+q".to_owned());
                    let _ = self.proxy.send_event(UserEvent::Exit);
                    return true;
                }
                PhysicalKey::Code(KeyCode::Tab) => {
                    let key = if shift { "ctrl+shift+tab" } else { "ctrl+tab" };
                    emit(format!("S1_EVENT shortcut key={key}"));
                    self.next_tab(if shift { -1 } else { 1 }, key);
                    return true;
                }
                PhysicalKey::Code(code) => {
                    let digit = match code {
                        KeyCode::Digit1 => Some(0),
                        KeyCode::Digit2 => Some(1),
                        KeyCode::Digit3 => Some(2),
                        KeyCode::Digit4 => Some(3),
                        KeyCode::Digit5 => Some(4),
                        KeyCode::Digit6 => Some(5),
                        KeyCode::Digit7 => Some(6),
                        KeyCode::Digit8 => Some(7),
                        KeyCode::Digit9 => Some(8),
                        _ => None,
                    };
                    if let Some(index) = digit {
                        emit(format!(
                            "S1_EVENT shortcut key=ctrl+{}",
                            index + 1
                        ));
                        self.select_tab(index, "ctrl_digit");
                        return true;
                    }
                }
                _ => {}
            }
        }

        if alt && !ctrl {
            match physical {
                PhysicalKey::Code(KeyCode::ArrowLeft) => {
                    emit("S1_EVENT shortcut key=alt+left".to_owned());
                    self.navigate_history(false);
                    return true;
                }
                PhysicalKey::Code(KeyCode::ArrowRight) => {
                    emit("S1_EVENT shortcut key=alt+right".to_owned());
                    self.navigate_history(true);
                    return true;
                }
                _ => {}
            }
        }

        if !ctrl && !alt {
            match physical {
                PhysicalKey::Code(KeyCode::F5) => {
                    emit("S1_EVENT shortcut key=f5".to_owned());
                    self.reload_active();
                    return true;
                }
                PhysicalKey::Code(KeyCode::F9) => {
                    emit("S1_EVENT shortcut key=f9".to_owned());
                    self.snapshot_active();
                    self.servo.spin_event_loop();
                    return true;
                }
                PhysicalKey::Code(KeyCode::F10) => {
                    emit("S1_EVENT shortcut key=f10".to_owned());
                    self.emit_state();
                    return true;
                }
                _ => {}
            }
        }

        // Respaldo por clave lógica cuando el layout no reporta PhysicalKey::Code.
        if ctrl && !alt {
            if let WinitKey::Character(text) = logical {
                match text.to_ascii_lowercase().as_str() {
                    "l" => {
                        emit("S1_EVENT shortcut key=ctrl+l".to_owned());
                        self.enter_address_mode();
                        return true;
                    }
                    "t" => {
                        emit("S1_EVENT shortcut key=ctrl+t".to_owned());
                        self.create_tab(newtab_url(), true, "ctrl_t");
                        return true;
                    }
                    "w" => {
                        emit("S1_EVENT shortcut key=ctrl+w".to_owned());
                        self.close_active_tab("ctrl_w");
                        return true;
                    }
                    "r" => {
                        emit("S1_EVENT shortcut key=ctrl+r".to_owned());
                        self.reload_active();
                        return true;
                    }
                    "q" => {
                        emit("S1_EVENT shortcut key=ctrl+q".to_owned());
                        let _ = self.proxy.send_event(UserEvent::Exit);
                        return true;
                    }
                    "1" => {
                        self.select_tab(0, "ctrl_digit");
                        return true;
                    }
                    "2" => {
                        self.select_tab(1, "ctrl_digit");
                        return true;
                    }
                    "3" => {
                        self.select_tab(2, "ctrl_digit");
                        return true;
                    }
                    _ => {}
                }
            }
        }

        false
    }
}

impl WebViewDelegate for AppState {
    fn notify_url_changed(&self, webview: WebView, url: Url) {
        let tag = self.webview_tag(&webview);
        emit(format!(
            "S1_EVENT url tab={tag} url={}",
            abbrev_url(&url)
        ));
    }

    fn notify_page_title_changed(&self, webview: WebView, title: Option<String>) {
        let tag = self.webview_tag(&webview);
        if tag == "addr" {
            if let Some(text) = &title {
                if let Some(payload) = text.strip_prefix("S1_ADDR_SUBMIT ") {
                    let _ = self
                        .proxy
                        .send_event(UserEvent::AddrSubmit(payload.to_owned()));
                    return;
                }
                if text.starts_with("S1_ADDR_CANCEL") {
                    let _ = self.proxy.send_event(UserEvent::AddrCancel);
                    return;
                }
                if text.starts_with("S1_ADDR_BAR") {
                    emit("S1_EVENT addr_title ready".to_owned());
                    return;
                }
            }
        }
        emit(format!(
            "S1_EVENT title tab={tag} {}",
            title.unwrap_or_default()
        ));
    }

    fn notify_load_status_changed(&self, webview: WebView, status: LoadStatus) {
        let tag = self.webview_tag(&webview);
        emit(format!("S1_EVENT load tab={tag} status={status:?}"));
        if tag == "addr" {
            if matches!(status, LoadStatus::Complete) {
                emit("S1_EVENT addr_ready".to_owned());
            }
            return;
        }
        if let Some(tab_id) = self.tab_id(&webview) {
            if self.config.post_load_js.is_some()
                && !self.post_load_done.get()
                && matches!(status, LoadStatus::Complete | LoadStatus::Stopped)
                && self
                    .active_tab()
                    .is_some_and(|(active_id, _, _)| active_id == tab_id)
            {
                self.post_load_done.set(true);
                let _ = self.proxy.send_event(UserEvent::PostLoad { tab_id });
            }
        }
    }

    fn notify_history_changed(&self, webview: WebView, entries: Vec<Url>, current: usize) {
        let tag = self.webview_tag(&webview);
        let urls: Vec<String> = entries
            .iter()
            .map(|entry| {
                let url = abbrev_url(entry);
                if url.contains(',') || url.contains(' ') {
                    format!("<{url}>")
                } else {
                    url
                }
            })
            .collect();
        emit(format!(
            "S1_EVENT history tab={tag} current={current} len={} urls={}",
            entries.len(),
            urls.join(",")
        ));
    }

    fn notify_new_frame_ready(&self, _webview: WebView) {
        self.window.request_redraw();
    }

    fn notify_closed(&self, webview: WebView) {
        let tag = self.webview_tag(&webview);
        emit(format!("S1_EVENT webview_closed tab={tag}"));
    }

    fn notify_crashed(&self, webview: WebView, reason: String, backtrace: Option<String>) {
        let tag = self.webview_tag(&webview);
        emit(format!(
            "S1_EVENT crash tab={tag} reason={} backtrace={:?}",
            json_escape(&reason),
            backtrace
        ));
    }

    fn show_console_message(&self, webview: WebView, level: ConsoleLogLevel, message: String) {
        let tag = self.webview_tag(&webview);
        emit(format!("S1_CONSOLE tab={tag} level={level:?} {message}"));
    }

    fn request_create_new(&self, parent_webview: WebView, request: CreateNewWebViewRequest) {
        emit("S1_EVENT popup_request".to_owned());
        let webview = request
            .builder(self.rendering_context.clone())
            .delegate(parent_webview.delegate())
            .hidpi_scale_factor(Scale::new(self.window.scale_factor() as f32))
            .build();
        self.pending_tabs.borrow_mut().push(webview);
        let _ = self.proxy.send_event(UserEvent::AdoptPendingTabs);
    }
}

enum App {
    Initial(Waker),
    Running(Rc<AppState>),
}

impl App {
    fn new(event_loop: &EventLoop<UserEvent>) -> Self {
        Self::Initial(Waker::new(event_loop))
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Initial(waker) = self {
            let config = match parse_args() {
                Ok(config) => config,
                Err(error) => {
                    eprintln!("S1_ERROR {error}");
                    event_loop.exit();
                    return;
                }
            };

            let display_handle = event_loop
                .display_handle()
                .expect("No se pudo obtener DisplayHandle");
            let window_attributes = Window::default_attributes()
                .with_title("Jupiter Servo S1")
                .with_inner_size(PhysicalSize::new(config.width, config.height));
            let window = event_loop
                .create_window(window_attributes)
                .expect("No se pudo crear la ventana winit");
            window.set_ime_allowed(true);
            let window_handle = window
                .window_handle()
                .expect("No se pudo obtener WindowHandle");

            let rendering_context = Rc::new(
                WindowRenderingContext::new(display_handle, window_handle, window.inner_size())
                    .expect("No se pudo crear WindowRenderingContext (GL/EGL)"),
            );
            let _ = rendering_context.make_current();

            let mut opts = Opts::default();
            opts.multiprocess = config.multiprocess;
            let mut preferences = Preferences::default();
            preferences.network_http_proxy_uri = String::new();
            preferences.network_https_proxy_uri = String::new();

            let servo = ServoBuilder::default()
                .opts(opts)
                .preferences(preferences)
                .event_loop_waker(waker.clone_box())
                .build();
            servo.setup_logging();

            let proxy = waker.0.clone();
            let tabs = config.tabs;
            let app_state = Rc::new(AppState {
                window,
                servo,
                rendering_context,
                tabs: RefCell::new(Vec::new()),
                active: Cell::new(None),
                address: RefCell::new(None),
                pending_tabs: RefCell::new(Vec::new()),
                next_tab_id: Cell::new(0),
                pointer: Cell::new(DevicePoint::new(0.0, 0.0)),
                modifiers: Cell::new(Modifiers::empty()),
                config: config.clone(),
                proxy,
                post_load_done: Cell::new(false),
            });

            emit(format!(
                "S1_EVENT window_ready pid={} size={}x{} tabs={} multiprocess={}",
                std::process::id(),
                config.width,
                config.height,
                tabs,
                config.multiprocess
            ));

            for index in 0..config.tabs as usize {
                app_state.create_tab(config.url.clone(), index == 0, "initial");
            }

            if let Some(seconds) = config.exit_after_secs {
                let exit_proxy = app_state.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(seconds));
                    let _ = exit_proxy.send_event(UserEvent::Exit);
                });
            }

            *self = Self::Running(app_state);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        let Self::Running(state) = self else {
            return;
        };
        state.servo.spin_event_loop();
        match event {
            UserEvent::Wake => {}
            UserEvent::Exit => event_loop.exit(),
            UserEvent::PostLoad { tab_id } => {
                let script = state.config.post_load_js.clone();
                if let Some(script) = script {
                    let webview = {
                        let tabs = state.tabs.borrow();
                        tabs.iter()
                            .find(|tab| tab.id == tab_id)
                            .map(|tab| tab.webview.clone())
                    };
                    if let Some(webview) = webview {
                        webview.evaluate_javascript(script, move |result| {
                            emit(format!(
                                "S1_EVAL tab={tab_id} post_load {}",
                                format_js_result(&result)
                            ));
                        });
                    }
                }
                state.servo.spin_event_loop();
            }
            UserEvent::AddrSubmit(payload) => {
                state.submit_address(&payload);
            }
            UserEvent::AddrCancel => {
                state.cancel_address_mode();
            }
            UserEvent::AdoptPendingTabs => {
                let pending: Vec<WebView> = state.pending_tabs.borrow_mut().drain(..).collect();
                for webview in pending {
                    state.push_existing_tab(webview, true, "window_open", None);
                }
                state.servo.spin_event_loop();
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Romper todos los ciclos AppState <-> WebViewDelegate (cada WebView
        // guarda Rc<AppState> como delegate y AppState guarda las WebView) para
        // que ServoInner::drop se ejecute y no haya SIGSEGV en destructores de
        // SpiderMonkey.
        if let Self::Running(state) = self {
            state.address.borrow_mut().take();
            state.pending_tabs.borrow_mut().clear();
            state.tabs.borrow_mut().clear();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Self::Running(state) = self else {
            return;
        };
        let state = Rc::clone(state);
        state.servo.spin_event_loop();

        match event {
            WindowEvent::CloseRequested => {
                emit("S1_EVENT close_requested".to_owned());
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                state.rendering_context.resize(new_size);
                {
                    let tabs = state.tabs.borrow();
                    for tab in tabs.iter() {
                        tab.webview.resize(new_size);
                    }
                }
                if let Some(overlay) = state.address.borrow().as_ref() {
                    overlay.resize(new_size);
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::RedrawRequested => {
                if let Some(webview) = state.visible_webview() {
                    webview.paint();
                }
                state.rendering_context.present();
            }
            WindowEvent::CursorMoved { position, .. } => {
                state
                    .pointer
                    .set(DevicePoint::new(position.x as f32, position.y as f32));
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(
                        state.pointer.get().into(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::MouseInput {
                state: button_state,
                button,
                ..
            } => {
                let action = match button_state {
                    ElementState::Pressed => MouseButtonAction::Down,
                    ElementState::Released => MouseButtonAction::Up,
                };
                let button = map_mouse_button(button);
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                        action,
                        button,
                        state.pointer.get().into(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy, mode) = match delta {
                    MouseScrollDelta::LineDelta(dx, dy) => {
                        ((dx * 76.0) as f64, (dy * 76.0) as f64, WheelMode::DeltaLine)
                    }
                    MouseScrollDelta::PixelDelta(PhysicalPosition { x, y }) => {
                        (x, y, WheelMode::DeltaPixel)
                    }
                };
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                        WheelDelta {
                            x: dx,
                            y: dy,
                            z: 0.0,
                            mode,
                        },
                        state.pointer.get().into(),
                        state.modifiers.get(),
                    )));
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                state.modifiers.set(map_modifiers(modifiers.state()));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if state.address_open() {
                    state.forward_key(&event);
                } else if state.handle_shortcut(&event) {
                    // atajo consumido por el shell
                } else {
                    state.forward_key(&event);
                }
                state.servo.spin_event_loop();
            }
            WindowEvent::Ime(winit::event::Ime::Commit(text)) => {
                if let Some(webview) = state.visible_webview() {
                    webview.notify_input_event(InputEvent::Ime(ImeEvent::Commit(text)));
                }
                state.servo.spin_event_loop();
            }
            _ => {}
        }
    }
}

fn map_modifiers(modifiers: ModifiersState) -> Modifiers {
    let mut out = Modifiers::empty();
    if modifiers.shift_key() {
        out |= Modifiers::SHIFT;
    }
    if modifiers.control_key() {
        out |= Modifiers::CONTROL;
    }
    if modifiers.alt_key() {
        out |= Modifiers::ALT;
    }
    if modifiers.super_key() {
        out |= Modifiers::META;
    }
    out
}

fn map_mouse_button(button: WinitMouseButton) -> ServoMouseButton {
    match button {
        WinitMouseButton::Left => ServoMouseButton::Primary,
        WinitMouseButton::Right => ServoMouseButton::Secondary,
        WinitMouseButton::Middle => ServoMouseButton::Auxiliary,
        WinitMouseButton::Back => ServoMouseButton::Back,
        WinitMouseButton::Forward => ServoMouseButton::Forward,
        WinitMouseButton::Other(value) => ServoMouseButton::Other(value),
    }
}

fn map_named_key(key: WinitNamedKey) -> Option<ServoNamedKey> {
    use ServoNamedKey as S;
    use WinitNamedKey as W;
    Some(match key {
        W::Alt => S::Alt,
        W::AltGraph => S::AltGraph,
        W::CapsLock => S::CapsLock,
        W::Control => S::Control,
        W::Shift => S::Shift,
        W::Meta | W::Super => S::Meta,
        W::Enter => S::Enter,
        W::Tab => S::Tab,
        W::ArrowDown => S::ArrowDown,
        W::ArrowLeft => S::ArrowLeft,
        W::ArrowRight => S::ArrowRight,
        W::ArrowUp => S::ArrowUp,
        W::End => S::End,
        W::Home => S::Home,
        W::PageDown => S::PageDown,
        W::PageUp => S::PageUp,
        W::Backspace => S::Backspace,
        W::Delete => S::Delete,
        W::Insert => S::Insert,
        W::Escape => S::Escape,
        _ => return None,
    })
}

fn format_js_result(result: &Result<JSValue, JavaScriptEvaluationError>) -> String {
    match result {
        Ok(value) => format_js_value(value),
        Err(error) => format!("ERROR {error:?}"),
    }
}

fn format_js_value(value: &JSValue) -> String {
    match value {
        JSValue::Undefined => "undefined".to_owned(),
        JSValue::Null => "null".to_owned(),
        JSValue::Boolean(value) => value.to_string(),
        JSValue::Number(value) => value.to_string(),
        JSValue::String(value) => value.clone(),
        JSValue::Element(value)
        | JSValue::ShadowRoot(value)
        | JSValue::Frame(value)
        | JSValue::Window(value) => value.clone(),
        JSValue::Array(values) => {
            let inner: Vec<String> = values.iter().map(format_js_value).collect();
            format!("[{}]", inner.join(","))
        }
        JSValue::Object(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(key, value)| format!("\"{key}\":{}", format_js_value(value)))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // En modo multiproceso, Servo relanza este ejecutable con este argumento.
    let raw_args: Vec<String> = env::args().collect();
    if let Some(index) = raw_args.iter().position(|arg| arg == "--content-process") {
        if let Some(token) = raw_args.get(index + 1) {
            servo::run_content_process(token.clone());
            return Ok(());
        }
    }

    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .ok();

    if let Err(error) = parse_args() {
        eprintln!("S1_ERROR {error}");
        std::process::exit(2);
    }

    emit(format!("S1_EVENT process_start pid={}", std::process::id()));

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new(&event_loop);
    Ok(event_loop.run_app(&mut app)?)
}
