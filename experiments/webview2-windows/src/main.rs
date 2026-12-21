//! Jupiter WebView2 PoC (solo Windows): ventana Win32 mínima + WebView2.
//!
//! Demuestra el mismo núcleo de producto sobre el runtime Edge WebView2 instalado:
//! arranque rápido en una ventana mínima, página de inicio interna (`data:`), navegación,
//! script de inicialización (equivalente a cosméticos/YouTube) y bloqueo de recursos por
//! `WebResourceRequested`, más atajos F5 / Alt+←/→ / F12.
//!
//! No es Rust puro (usa Blink/V8/Edge WebView2), no sustituye a CEF en Linux y no se mergea
//! a `master`: es la PoC de recursos de `experiments/webview2-windows`.

#![windows_subsystem = "windows"]

use std::cell::RefCell;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Instant;

use webview2_com::{
    AcceleratorKeyPressedEventHandler, AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, DocumentTitleChangedEventHandler,
    Microsoft::Web::WebView2::Win32::*, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    WebResourceRequestedEventHandler, take_pwstr,
};
use windows::Win32::Foundation::{E_FAIL, E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::core::BOOL;
use windows::Win32::Graphics::Gdi::UpdateWindow;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    self, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
    GetMessageW, GetWindowRect, MSG, PostQuitMessage, RegisterClassW, SW_SHOW, SetWindowPos,
    SetWindowTextW, ShowWindow, TranslateMessage, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};
use windows::core::{PCWSTR, PWSTR, w};

static START: OnceLock<Instant> = OnceLock::new();
static LOG_FILE: OnceLock<Mutex<Option<fs::File>>> = OnceLock::new();

thread_local! {
    static CONTROLLER: RefCell<Option<ICoreWebView2Controller>> = const { RefCell::new(None) };
    static WEBVIEW: RefCell<Option<ICoreWebView2>> = const { RefCell::new(None) };
}

const START_HTML: &str = r##"<!doctype html><html lang="es"><head><meta charset="utf-8"><meta name="color-scheme" content="dark"><title>Nueva pestaña — Jupiter WebView2</title><style>
:root{--bg:#0b0d12;--surface:#161a25;--border:rgba(255,255,255,.09);--text:#eef1f7;--muted:#8e96ac;--accent:#7c6cff;--accent2:#9fb8ff}
*{box-sizing:border-box}html,body{height:100%;margin:0}
body{background:radial-gradient(900px 500px at 12% -8%,rgba(124,108,255,.22),transparent 62%),radial-gradient(900px 560px at 92% 4%,rgba(159,184,255,.12),transparent 58%),var(--bg);color:var(--text);font-family:'Segoe UI Variable Text','Segoe UI',system-ui,sans-serif;display:flex;justify-content:center;align-items:center}
.banner{position:fixed;top:14px;left:16px;right:16px;display:flex;justify-content:space-between;align-items:center;color:var(--muted);font-size:12px}
.brand{display:flex;align-items:center;gap:9px;font-weight:700;color:#fff}.orb{width:24px;height:24px;border-radius:50%;background:radial-gradient(circle at 34% 28%,#ffe2b0 0%,#f3a35c 42%,#c86f38 76%,#8f4a25 100%);box-shadow:0 0 18px rgba(232,149,74,.42)}
.pill{padding:4px 10px;border-radius:999px;border:1px solid rgba(124,108,255,.32);background:rgba(124,108,255,.12);color:#c9c2ff;font-size:10px;font-weight:700;letter-spacing:.10em}
.hero{width:min(760px,92%);display:flex;flex-direction:column;align-items:center;text-align:center}
h1{margin:0;font-size:50px;letter-spacing:-.04em;line-height:1;font-weight:800;background:linear-gradient(120deg,#fff 15%,#d6d0ff 58%,#9fb8ff);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{margin:10px 0 26px;color:var(--muted);font-size:14px}
form{width:min(620px,100%);display:flex;gap:8px}
input{flex:1;height:52px;border-radius:16px;border:1px solid rgba(255,255,255,.11);background:linear-gradient(180deg,rgba(25,29,40,.9),rgba(17,19,27,.9));color:#fff;font:inherit;font-size:15px;padding:0 18px;outline:none}
input:focus{border-color:rgba(124,108,255,.85);box-shadow:0 0 0 4px rgba(124,108,255,.18)}
button{height:52px;padding:0 18px;border-radius:16px;border:0;font:inherit;font-weight:700;color:#141824;background:linear-gradient(135deg,#d6d0ff,#9fb8ff);cursor:pointer}
.cards{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px;width:min(680px,100%);margin-top:22px}
.cards a{display:flex;align-items:center;gap:10px;padding:11px 12px;border-radius:14px;background:rgba(19,22,32,.7);border:1px solid rgba(255,255,255,.07);color:#e8ebf5;text-decoration:none;font-weight:650;font-size:13px;text-align:left}
.cards a:hover{border-color:rgba(124,108,255,.5);background:rgba(31,36,51,.92)}
.tile{width:30px;height:30px;border-radius:9px;display:grid;place-items:center;font-weight:800;font-size:12px;color:#0c0e16;background:linear-gradient(135deg,#d9d2ff,#9b8fff);flex:0 0 auto}
.tag{background:linear-gradient(135deg,#ffd3a1,#ff9d6c)}.tag2{background:linear-gradient(135deg,#9ff0d1,#63d5a8)}.tag3{background:linear-gradient(135deg,#d7e3ff,#9fb8ff)}
.status{margin-top:20px;font-size:12px;color:var(--muted)}.ok{color:#9ff0c6}
#cookie-banner{margin-top:14px;padding:6px 12px;border-radius:999px;background:rgba(255,210,138,.12);border:1px solid rgba(255,210,138,.35);color:#ffd8a1;font-size:12px}
#AC_ad{margin-top:10px;color:#ff9b9b;font-size:12px}
</style></head><body>
<div class="banner"><div class="brand"><span class="orb"></span>Jupiter</div><span class="pill">RUST · WEBVIEW2 POC</span></div>
<main class="hero"><h1>Jupiter</h1><p class="sub">PoC WebView2 · motor Chromium de Edge compartido, sin runtime CEF</p>
<form action="https://www.google.com/search" method="GET"><input name="q" autofocus autocomplete="off" placeholder="Busca en la web o escribe una dirección"><button type="submit">Buscar</button></form>
<div class="cards">
<a href="https://example.com/"><span class="tile">E</span>Example</a>
<a href="https://es.wikipedia.org/wiki/Wikipedia:Portada"><span class="tile tag">W</span>Wikipedia</a>
<a href="https://github.com/"><span class="tile tag2">G</span>GitHub</a>
<a href="https://news.ycombinator.com/"><span class="tile tag3">H</span>Hacker News</a>
</div>
<div class="status">Init: <span id="init-state">comprobando…</span></div>
<div id="cookie-banner">Aviso de cookies que el script de inicio debe ocultar</div>
<div id="AC_ad">Anuncio genérico que el CSS cosmético debe ocultar</div>
</main>
<script>document.getElementById('init-state').textContent = window.__JUPITER_WV2_INIT__ ? 'OK (' + window.__JUPITER_WV2_INIT__ + ')' : 'no ejecutado';</script>
</body></html>"##;

const INIT_JS: &str = r#"(function(){
  window.__JUPITER_WV2_INIT__ = 1;
  function injectCosmetic(){
    if (!document.documentElement) return;
    var s = document.createElement('style');
    s.id = 'jupiter-wv2-cosmetic';
    s.textContent = '#AC_ad,#cookie-banner{display:none !important}';
    (document.head || document.documentElement).appendChild(s);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', injectCosmetic);
  else injectCosmetic();
  injectCosmetic();
})();"#;

fn init_log(path: &str) {
    let _ = START.set(Instant::now());
    let file = OpenOptions::new().create(true).append(true).open(path).ok();
    let _ = LOG_FILE.set(Mutex::new(file));
}

fn log(msg: &str) {
    let ms = START
        .get()
        .map(|s| s.elapsed().as_secs_f64() * 1000.0)
        .unwrap_or(0.0);
    if let Some(m) = LOG_FILE.get() {
        if let Ok(mut guard) = m.lock() {
            if let Some(file) = guard.as_mut() {
                let _ = writeln!(file, "{ms:.0}ms {msg}");
                let _ = file.flush();
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn short_url(u: &str) -> String {
    if u.len() > 96 {
        format!("{}…", &u[..96])
    } else {
        u.to_string()
    }
}

fn should_block(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("/ad.png")
        || lower.contains("doubleclick.net")
        || lower.contains("googlesyndication.com")
}

fn html_data_url(html: &str) -> String {
    let mut out = String::with_capacity(html.len() * 2 + 32);
    out.push_str("data:text/html;charset=utf-8,");
    for b in html.bytes() {
        match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WindowsAndMessaging::WM_SIZE => {
            let mut rect = RECT::default();
            let _ = unsafe { GetClientRect(hwnd, &mut rect) };
            let controller = CONTROLLER.with(|c| c.borrow().clone());
            if let Some(controller) = controller {
                let _ = unsafe { controller.SetBounds(rect) };
            }
            LRESULT(0)
        }
        WindowsAndMessaging::WM_SETFOCUS => {
            let controller = CONTROLLER.with(|c| c.borrow().clone());
            if let Some(controller) = controller {
                let _ = unsafe {
                    controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)
                };
            }
            LRESULT(0)
        }
        WindowsAndMessaging::WM_CLOSE => {
            let _ = unsafe { DestroyWindow(hwnd) };
            LRESULT(0)
        }
        WindowsAndMessaging::WM_DESTROY => {
            let controller = CONTROLLER.with(|c| c.borrow_mut().take());
            if let Some(controller) = controller {
                let _ = unsafe { controller.Close() };
            }
            WEBVIEW.with(|w| {
                let _ = w.borrow_mut().take();
            });
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

type PocResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> PocResult<()> {
    let args: Vec<String> = env::args().collect();
    let mut url_arg: Option<String> = None;
    let mut user_data_arg: Option<String> = None;
    let mut log_arg: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--url" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    url_arg = Some(v.clone());
                }
            }
            "--user-data" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    user_data_arg = Some(v.clone());
                }
            }
            "--log" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    log_arg = Some(v.clone());
                }
            }
            other if !other.starts_with("--") && url_arg.is_none() => {
                url_arg = Some(other.to_string());
            }
            _ => {}
        }
        i += 1;
    }

    let log_path = log_arg.unwrap_or_else(|| {
        env::temp_dir()
            .join("jupiter-wv2-poc.log")
            .to_string_lossy()
            .into_owned()
    });
    init_log(&log_path);
    log(&format!("START pid={}", std::process::id()));

    let local_app_data = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let user_data = user_data_arg
        .map(PathBuf::from)
        .unwrap_or_else(|| local_app_data.join("JupiterRustWebView2Poc"));
    fs::create_dir_all(&user_data)?;
    log(&format!("USER_DATA {}", user_data.display()));

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    unsafe {
        HiDpi::SetProcessDpiAwareness(HiDpi::PROCESS_PER_MONITOR_DPI_AWARE)?;
    }

    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let class_name = w!("JupiterWebView2Poc");
    let window_class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: hinstance,
        lpszClassName: class_name,
        ..Default::default()
    };
    unsafe { RegisterClassW(&window_class) };
    let title_wide = wide("Jupiter Rust · WebView2 PoC");
    let hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            class_name,
            PCWSTR(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            175,
            5,
            1600,
            980,
            None,
            None,
            Some(hinstance),
            None,
        )?
    };

    // Ajustar el área cliente a 1266×754 DIP (1582×942 físicos a 125 %), el mismo viewport
    // que la ventana CEF de Jupiter a 1280×860, para que la medición de página sea comparable.
    {
        let mut wr = RECT::default();
        let mut cr = RECT::default();
        unsafe {
            GetWindowRect(hwnd, &mut wr)?;
            GetClientRect(hwnd, &mut cr)?;
        }
        let extra_w = (wr.right - wr.left) - (cr.right - cr.left);
        let extra_h = (wr.bottom - wr.top) - (cr.bottom - cr.top);
        unsafe {
            SetWindowPos(
                hwnd,
                None,
                175,
                5,
                1582 + extra_w,
                942 + extra_h,
                WindowsAndMessaging::SWP_NOZORDER | WindowsAndMessaging::SWP_NOACTIVATE,
            )?;
        }
    }
    log("WINDOW_CREATED");

    // Opciones: argumentos extra (p. ej. puerto CDP opt-in) y sin tracking prevention de Edge
    // para que el bloqueo lo haga nuestro WebResourceRequested (equivalente a Escudos).
    let mut browser_args = String::new();
    if let Ok(port) = env::var("JUPITER_WV2_CDP_PORT") {
        if !port.trim().is_empty() {
            browser_args.push_str(&format!(
                "--remote-debugging-port={} --remote-allow-origins=*",
                port.trim()
            ));
        }
    }
    if let Ok(extra) = env::var("JUPITER_WV2_BROWSER_ARGS") {
        if !extra.trim().is_empty() {
            if !browser_args.is_empty() {
                browser_args.push(' ');
            }
            browser_args.push_str(extra.trim());
        }
    }
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe {
        options.set_additional_browser_arguments(browser_args);
        options.set_enable_tracking_prevention(false);
    }
    let options: ICoreWebView2EnvironmentOptions = options.into();

    let user_data_wide = wide(user_data.to_string_lossy().as_ref());
    let environment = {
        let (tx, rx) = mpsc::channel();
        CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                CreateCoreWebView2EnvironmentWithOptions(
                    PCWSTR::null(),
                    PCWSTR(user_data_wide.as_ptr()),
                    &options,
                    &handler,
                )
                .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |error_code, environment| -> windows::core::Result<()> {
                error_code?;
                tx.send(environment.ok_or_else(|| windows::core::Error::from(E_POINTER)))
                    .map_err(|_| windows::core::Error::from(E_FAIL))?;
                Ok(())
            }),
        )?;
        rx.recv()
            .map_err(|_| webview2_com::Error::SendError)??
    };
    log("ENV_READY");

    let controller = {
        let (tx, rx) = mpsc::channel();
        let env = environment.clone();
        CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                env.CreateCoreWebView2Controller(hwnd, &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |error_code, controller| -> windows::core::Result<()> {
                error_code?;
                tx.send(controller.ok_or_else(|| windows::core::Error::from(E_POINTER)))
                    .map_err(|_| windows::core::Error::from(E_FAIL))?;
                Ok(())
            }),
        )?;
        rx.recv()
            .map_err(|_| webview2_com::Error::SendError)??
    };

    let mut client_rect = RECT::default();
    unsafe { GetClientRect(hwnd, &mut client_rect)? };
    unsafe {
        controller.SetBounds(client_rect)?;
        controller.SetIsVisible(true)?;
    }
    let webview = unsafe { controller.CoreWebView2()? };
    log(&format!(
        "CONTROLLER_READY viewport={}x{}",
        client_rect.right - client_rect.left,
        client_rect.bottom - client_rect.top
    ));
    CONTROLLER.with(|c| {
        *c.borrow_mut() = Some(controller.clone());
    });
    WEBVIEW.with(|w| {
        *w.borrow_mut() = Some(webview.clone());
    });

    // Script de inicio (cosméticos / preparación de página antes de sus scripts).
    let init_js = wide(INIT_JS);
    {
        let wv = webview.clone();
        AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                wv.AddScriptToExecuteOnDocumentCreated(PCWSTR(init_js.as_ptr()), &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(|error_code, _id| -> windows::core::Result<()> {
                error_code?;
                Ok(())
            }),
        )?;
    }
    log("INIT_SCRIPT_READY");

    let mut token = 0i64;
    let title_handler = DocumentTitleChangedEventHandler::create(Box::new(move |sender, _args| {
        if let Some(wv) = sender {
            let mut ptr = PWSTR::null();
            if unsafe { wv.DocumentTitle(&mut ptr) }.is_ok() {
                let title = take_pwstr(ptr);
                if !title.is_empty() {
                    let full = format!("{title} - Jupiter Rust (WebView2 PoC)");
                    let w = wide(&full);
                    unsafe {
                        let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
                    }
                    log(&format!("TITLE {}", short_url(&title)));
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_DocumentTitleChanged(&title_handler, &mut token)? };

    let start_handler = NavigationStartingEventHandler::create(Box::new(|_sender, args| {
        if let Some(args) = args {
            let mut ptr = PWSTR::null();
            if unsafe { args.Uri(&mut ptr) }.is_ok() {
                log(&format!("NAV_START {}", short_url(&take_pwstr(ptr))));
            }
        }
        Ok(())
    }));
    unsafe { webview.add_NavigationStarting(&start_handler, &mut token)? };

    let completed_handler = NavigationCompletedEventHandler::create(Box::new(|_sender, args| {
        let mut ok = false;
        if let Some(args) = args {
            let mut b = BOOL(0);
            if unsafe { args.IsSuccess(&mut b) }.is_ok() {
                ok = b.as_bool();
            }
        }
        log(&format!("NAV_DONE success={ok}"));
        Ok(())
    }));
    unsafe { webview.add_NavigationCompleted(&completed_handler, &mut token)? };

    let popup_handler = NewWindowRequestedEventHandler::create(Box::new(|sender, args| {
        if let Some(args) = args {
            let mut ptr = PWSTR::null();
            if unsafe { args.Uri(&mut ptr) }.is_ok() {
                let uri = take_pwstr(ptr);
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("POPUP_SAME_TAB {}", short_url(&uri)));
                if let Some(wv) = sender {
                    let w = wide(&uri);
                    let _ = unsafe { wv.Navigate(PCWSTR(w.as_ptr())) };
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_NewWindowRequested(&popup_handler, &mut token)? };

    // Bloqueo de recursos (equivalente mínimo a Escudos): responde 403 a anuncios locales
    // y dominios de anuncios conocidos sin salir a la red cuando se cancela.
    let env_for_block = environment.clone();
    unsafe {
        webview.AddWebResourceRequestedFilter(
            w!("*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        )?;
    }
    let block_handler = WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
        unsafe {
            if let Some(args) = args {
                if let Ok(request) = args.Request() {
                    let mut ptr = PWSTR::null();
                    if request.Uri(&mut ptr).is_ok() {
                        let uri = take_pwstr(ptr);
                        if should_block(&uri) {
                            let response = env_for_block.CreateWebResourceResponse(
                                None::<&windows::Win32::System::Com::IStream>,
                                403,
                                w!("Blocked"),
                                w!("Content-Type: text/plain"),
                            );
                            if let Ok(response) = response {
                                let _ = args.SetResponse(&response);
                                log(&format!("BLOCKED {}", short_url(&uri)));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_WebResourceRequested(&block_handler, &mut token)? };
    log("BLOCKER_READY");

    // Atajos propios: F5 recargar, Alt+←/→ historial, F12 DevTools.
    let accel_handler = AcceleratorKeyPressedEventHandler::create(Box::new(|sender, args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
        let mut vk = 0u32;
        let mut lparam = 0i32;
        unsafe {
            let _ = args.KeyEventKind(&mut kind);
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                return Ok(());
            }
            let _ = args.VirtualKey(&mut vk);
            let _ = args.KeyEventLParam(&mut lparam);
        }
        let alt = (lparam & (1 << 29)) != 0;
        let _controller = sender;
        let webview = WEBVIEW.with(|w| w.borrow().clone());
        let Some(wv) = webview else { return Ok(()) };
        match vk {
            0x74 => {
                let _ = unsafe { wv.Reload() };
                let _ = unsafe { args.SetHandled(true) };
                log("KEY F5 reload");
            }
            0x25 if alt => {
                let _ = unsafe { wv.GoBack() };
                let _ = unsafe { args.SetHandled(true) };
                log("KEY Alt+Left back");
            }
            0x27 if alt => {
                let _ = unsafe { wv.GoForward() };
                let _ = unsafe { args.SetHandled(true) };
                log("KEY Alt+Right forward");
            }
            0x7B => {
                let _ = unsafe { wv.OpenDevToolsWindow() };
                let _ = unsafe { args.SetHandled(true) };
                log("KEY F12 devtools");
            }
            _ => {}
        }
        Ok(())
    }));
    unsafe { controller.add_AcceleratorKeyPressed(&accel_handler, &mut token)? };

    let target = url_arg.unwrap_or_else(|| html_data_url(START_HTML));
    let target_wide = wide(&target);
    log(&format!("NAVIGATE {}", short_url(&target)));
    unsafe { webview.Navigate(PCWSTR(target_wide.as_ptr()))? };
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
    }
    log("WINDOW_SHOWN");

    let mut msg = MSG::default();
    loop {
        let r = unsafe { GetMessageW(&mut msg, None, 0, 0) }.0;
        if r == 0 || r == -1 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let ctrl = CONTROLLER.with(|c| c.borrow_mut().take());
    if let Some(ctrl) = ctrl {
        let _ = unsafe { ctrl.Close() };
    }
    WEBVIEW.with(|w| {
        let _ = w.borrow_mut().take();
    });
    log("EXIT");
    Ok(())
}
