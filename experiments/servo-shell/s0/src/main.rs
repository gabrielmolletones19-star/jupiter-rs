//! Shell mínimo de laboratorio (Jupiter Rust, hito S0) sobre Servo 0.9.0.
//!
//! Basado en `examples/winit_minimal.rs` del crate `servo` 0.9.0, ampliado con:
//! - página local (`file://`) o HTTP (p. ej. `http://127.0.0.1:...`);
//! - reenvío de teclado/IME, ratón, rueda y scroll desde winit a la API de Servo;
//! - registro de URL/título/estado de carga/consola por stdout (`S0_EVENT ...`);
//! - `--post-load-js` y `--self-test` para comprobar título, scroll y entrada;
//! - `--exit-after-seconds` y modo `--multiprocess` para medir procesos.

use std::cell::{Cell, RefCell};
use std::env;
use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use euclid::Scale;
use servo::{
    Code, ConsoleLogLevel, DevicePoint, EventLoopWaker, ImeEvent, InputEvent, JSValue,
    JavaScriptEvaluationError, Key, KeyState, KeyboardEvent, LoadStatus, Location, Modifiers,
    MouseButton as ServoMouseButton, MouseButtonAction, MouseButtonEvent, MouseMoveEvent,
    NamedKey as ServoNamedKey, Opts, Preferences, RenderingContext, Servo, ServoBuilder, WebView,
    WebViewBuilder, WebViewDelegate, WheelDelta, WheelEvent, WheelMode, WindowRenderingContext,
};
use url::Url;
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey as WinitNamedKey};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowId};

fn emit(line: impl AsRef<str>) {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{}", line.as_ref());
    let _ = lock.flush();
}

#[derive(Clone, Debug)]
struct Config {
    url: Url,
    width: u32,
    height: u32,
    multiprocess: bool,
    exit_after_secs: Option<u64>,
    post_load_js: Option<String>,
    self_test: bool,
}

fn print_usage(program: &str) {
    eprintln!(
        "Uso: {program} [OPCIONES] <url-o-ruta>\n\
         \n\
         Opciones:\n\
           --width N                 Ancho de ventana en píxeles físicos (defecto 1024)\n\
           --height N                Alto de ventana en píxeles físicos (defecto 768)\n\
           --multiprocess            Activa Opts.multiprocess (proceso de contenido aparte)\n\
           --exit-after-seconds N    Cierra la ventana automáticamente a los N segundos\n\
           --post-load-js SCRIPT     Evalúa SCRIPT al completar la carga e imprime S0_EVAL\n\
           --self-test               Tras cargar: foco, rueda e IME sintéticos; imprime S0_SELFTEST y sale\n\
           --help                    Muestra esta ayuda"
    );
}

fn parse_args() -> Result<Config, String> {
    let program = env::args().next().unwrap_or_else(|| "servo-s0-shell".to_owned());
    let mut url_arg: Option<String> = None;
    let mut width = 1024u32;
    let mut height = 768u32;
    let mut multiprocess = false;
    let mut exit_after_secs = None;
    let mut post_load_js = None;
    let mut self_test = false;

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
            "--self-test" => self_test = true,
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

    let raw = url_arg.ok_or_else(|| "falta <url-o-ruta> (usa --help)".to_owned())?;
    let url = if raw.starts_with("http://")
        || raw.starts_with("https://")
        || raw.starts_with("file://")
        || raw.starts_with("data:")
    {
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
        multiprocess,
        exit_after_secs,
        post_load_js,
        self_test,
    })
}

#[derive(Clone, Debug)]
enum UserEvent {
    Wake,
    Exit,
    PostLoad,
    SelfTestInput,
    SelfTestSnapshot,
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
        // Durante el apagado de Servo puede llegar un wake cuando el event loop
        // ya está cerrado; es esperado y no debe ensuciar el log como error.
        let _ = self.0.send_event(UserEvent::Wake);
    }
}

struct AppState {
    window: Window,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    webviews: RefCell<Vec<WebView>>,
    pointer: Cell<DevicePoint>,
    modifiers: Cell<Modifiers>,
    config: Config,
    proxy: EventLoopProxy<UserEvent>,
    post_load_done: Cell<bool>,
}

impl AppState {
    fn latest_webview(&self) -> Option<WebView> {
        self.webviews.borrow().last().cloned()
    }

    fn send_self_test_input(&self) {
        let Some(webview) = self.latest_webview() else {
            emit("S0_WARN self_test sin webview");
            return;
        };
        let center = DevicePoint::new(self.config.width as f32 / 2.0, self.config.height as f32 / 2.0);
        webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(center.into())));
        webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
            WheelDelta {
                x: 0.0,
                y: -600.0,
                z: 0.0,
                mode: WheelMode::DeltaPixel,
            },
            center.into(),
            Modifiers::default(),
        )));
        webview.notify_input_event(InputEvent::Ime(ImeEvent::Commit("motor".to_owned())));
        emit("S0_EVENT self_test_input wheel=-600px ime=motor");
    }

    fn run_post_load(&self) {
        if let Some(script) = &self.config.post_load_js {
            if let Some(webview) = self.latest_webview() {
                webview.evaluate_javascript(script.clone(), |result| {
                    emit(format!("S0_EVAL {}", format_js_result(&result)));
                });
            }
        }
        if self.config.self_test {
            if let Some(webview) = self.latest_webview() {
                let proxy = self.proxy.clone();
                webview.evaluate_javascript(
                    "var q=document.getElementById('q'); if (q) q.focus(); 'focused'",
                    move |result| {
                        emit(format!("S0_EVAL focus {}", format_js_result(&result)));
                        let _ = proxy.send_event(UserEvent::SelfTestInput);
                    },
                );
            }
        }
    }

    fn run_self_test_snapshot(&self) {
        let Some(webview) = self.latest_webview() else {
            return;
        };
        let script = "JSON.stringify({title:document.title,url:location.href,scrollY:Math.round(window.scrollY),input:(document.getElementById('q')||{}).value||'',clicks:window.__s0Clicks||0})";
        let proxy = self.proxy.clone();
        webview.evaluate_javascript(script, move |result| {
            emit(format!("S0_SELFTEST {}", format_js_result(&result)));
            let _ = proxy.send_event(UserEvent::Exit);
        });
    }
}

impl WebViewDelegate for AppState {
    fn notify_url_changed(&self, _webview: WebView, url: Url) {
        emit(format!("S0_EVENT url {url}"));
    }

    fn notify_page_title_changed(&self, _webview: WebView, title: Option<String>) {
        emit(format!("S0_EVENT title {}", title.unwrap_or_default()));
    }

    fn notify_load_status_changed(&self, _webview: WebView, status: LoadStatus) {
        emit(format!("S0_EVENT load {status:?}"));
        if matches!(status, LoadStatus::Complete | LoadStatus::Stopped) && !self.post_load_done.get()
        {
            self.post_load_done.set(true);
            let _ = self.proxy.send_event(UserEvent::PostLoad);
        }
    }

    fn notify_new_frame_ready(&self, _webview: WebView) {
        self.window.request_redraw();
    }

    fn notify_crashed(&self, _webview: WebView, reason: String, backtrace: Option<String>) {
        emit(format!("S0_EVENT crash reason={reason} backtrace={backtrace:?}"));
    }

    fn show_console_message(&self, _webview: WebView, level: ConsoleLogLevel, message: String) {
        emit(format!("S0_CONSOLE {level:?} {message}"));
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
                    eprintln!("S0_ERROR {error}");
                    event_loop.exit();
                    return;
                }
            };

            let display_handle = event_loop
                .display_handle()
                .expect("No se pudo obtener DisplayHandle");
            let window_attributes = Window::default_attributes()
                .with_title("Jupiter Servo S0")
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

            // Para el modo multiproceso, Servo lanza este mismo ejecutable con
            // `--content-process <token>` (ver `run_content_process` en servo).
            let proxy = waker.0.clone();
            let app_state = Rc::new(AppState {
                window,
                servo,
                rendering_context,
                webviews: RefCell::new(Vec::new()),
                pointer: Cell::new(DevicePoint::new(0.0, 0.0)),
                modifiers: Cell::new(Modifiers::empty()),
                config: config.clone(),
                proxy: proxy.clone(),
                post_load_done: Cell::new(false),
            });

            let webview = WebViewBuilder::new(&app_state.servo, app_state.rendering_context.clone())
                .url(config.url.clone())
                .hidpi_scale_factor(Scale::new(app_state.window.scale_factor() as f32))
                .delegate(app_state.clone())
                .build();
            webview.set_focused(true);
            app_state.webviews.borrow_mut().push(webview);
            emit(format!(
                "S0_EVENT window_ready pid={} url={} size={}x{} multiprocess={}",
                std::process::id(),
                config.url,
                config.width,
                config.height,
                config.multiprocess
            ));

            if let Some(seconds) = config.exit_after_secs {
                let exit_proxy = proxy.clone();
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
            UserEvent::PostLoad => {
                state.run_post_load();
                state.servo.spin_event_loop();
            }
            UserEvent::SelfTestInput => {
                state.send_self_test_input();
                state.servo.spin_event_loop();
                let proxy = state.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(800));
                    let _ = proxy.send_event(UserEvent::SelfTestSnapshot);
                });
            }
            UserEvent::SelfTestSnapshot => {
                state.run_self_test_snapshot();
                state.servo.spin_event_loop();
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Romper el ciclo AppState <-> WebViewDelegate (webview guarda Rc<AppState>
        // y AppState guarda WebView) para que `Servo` se destruya de verdad al salir;
        // si no, ServoInner::drop no se ejecuta y los destructores estáticos de
        // SpiderMonkey pueden segfaultear al terminar el proceso.
        if let Self::Running(state) = self {
            state.webviews.borrow_mut().clear();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();

            match event {
                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }
                WindowEvent::Resized(new_size) => {
                    state.rendering_context.resize(new_size);
                    if let Some(webview) = state.latest_webview() {
                        webview.resize(new_size);
                    }
                    state.servo.spin_event_loop();
                }
                WindowEvent::RedrawRequested => {
                    if let Some(webview) = state.latest_webview() {
                        webview.paint();
                    }
                    state.rendering_context.present();
                }
                WindowEvent::CursorMoved { position, .. } => {
                    state
                        .pointer
                        .set(DevicePoint::new(position.x as f32, position.y as f32));
                    if let Some(webview) = state.latest_webview() {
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
                    if let Some(webview) = state.latest_webview() {
                        webview.notify_input_event(InputEvent::MouseButton(
                            MouseButtonEvent::new(action, button, state.pointer.get().into()),
                        ));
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
                    if let Some(webview) = state.latest_webview() {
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
                    let key = match &event.logical_key {
                        WinitKey::Character(text) => Some(Key::Character(text.to_string())),
                        WinitKey::Named(WinitNamedKey::Space) => {
                            Some(Key::Character(" ".to_owned()))
                        }
                        WinitKey::Named(named) => map_named_key(*named).map(Key::Named),
                        _ => None,
                    };
                    let key_state = match event.state {
                        ElementState::Pressed => KeyState::Down,
                        ElementState::Released => KeyState::Up,
                    };
                    if let Some(key) = key {
                        if let Some(webview) = state.latest_webview() {
                            webview.notify_input_event(InputEvent::Keyboard(
                                KeyboardEvent::new_without_event(
                                    key_state,
                                    key,
                                    Code::Unidentified,
                                    Location::Standard,
                                    state.modifiers.get(),
                                    event.repeat,
                                    false,
                                ),
                            ));
                        }
                        state.servo.spin_event_loop();
                    }
                }
                WindowEvent::Ime(winit::event::Ime::Commit(text)) => {
                    if let Some(webview) = state.latest_webview() {
                        webview.notify_input_event(InputEvent::Ime(ImeEvent::Commit(text)));
                    }
                    state.servo.spin_event_loop();
                }
                _ => {}
            }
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
    // En modo multiproceso, Servo relanza el ejecutable con este argumento.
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

    // Validar argumentos antes de crear el event loop para fallar rápido y claro.
    if let Err(error) = parse_args() {
        eprintln!("S0_ERROR {error}");
        std::process::exit(2);
    }

    emit(format!("S0_EVENT process_start pid={}", std::process::id()));

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new(&event_loop);
    Ok(event_loop.run_app(&mut app)?)
}
