//! Jupiter WebView2 PoC (solo Windows): ventana Win32 mínima + WebView2 multipestaña.
//!
//! Demuestra el mismo núcleo de producto sobre el runtime Edge WebView2 instalado:
//! arranque rápido en una ventana mínima, página de inicio interna (`data:`), navegación,
//! script de inicialización (equivalente a cosméticos/YouTube) y bloqueo de recursos por
//! `WebResourceRequested`, más **pestañas reales**: cada pestaña es su propio
//! `ICoreWebView2Controller`/`ICoreWebView2` emparentado al mismo HWND, con barra GDI mínima
//! (clic para cambiar/cerrar, botón `+`) y atajos Ctrl+T / Ctrl+W / Ctrl+Tab / Ctrl+1..9
//! además de F5 / Alt+←/→ / F12.
//!
//! No es Rust puro (usa Blink/V8/Edge WebView2), no sustituye a CEF en Linux y no se mergea
//! a `master`: es la PoC de recursos de `experiments/webview2-windows`.

#![windows_subsystem = "windows"]

use std::cell::{Cell, RefCell};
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
    SourceChangedEventHandler, TrySuspendCompletedHandler, WebResourceRequestedEventHandler,
    take_pwstr,
};
use windows::Win32::Foundation::{
    COLORREF, E_FAIL, E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DEFAULT_PITCH, DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint, FillRect, HDC, HFONT,
    HGDIOBJ,
    InvalidateRect, OUT_DEFAULT_PRECIS, PAINTSTRUCT, SelectObject, SetBkColor, SetBkMode,
    SetTextColor, TRANSPARENT, UpdateWindow, VARIABLE_PITCH,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    self, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
    GetMessageW, GetWindowRect, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOW,
    SetWindowPos, SetWindowTextW, ShowWindow, TranslateMessage, WNDCLASSW, WS_OVERLAPPEDWINDOW,
    WS_VISIBLE,
};
use windows::core::{BOOL, Interface, PCWSTR, PWSTR, w};

static START: OnceLock<Instant> = OnceLock::new();
static LOG_FILE: OnceLock<Mutex<Option<fs::File>>> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum TabMode {
    Hide,
    Discard,
}

struct Tab {
    id: u32,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    title: String,
    url: String,
    activated: bool,
    suspended: bool,
    discarded: bool,
}

thread_local! {
    static TABS: RefCell<Vec<Tab>> = const { RefCell::new(Vec::new()) };
    static ACTIVE: Cell<usize> = const { Cell::new(0) };
    static ENVIRONMENT: RefCell<Option<ICoreWebView2Environment>> = const { RefCell::new(None) };
    static START_PAGE: RefCell<String> = const { RefCell::new(String::new()) };
    static DPI: Cell<u32> = const { Cell::new(96) };
    static MAIN_HWND: Cell<Option<HWND>> = const { Cell::new(None) };
    static NEXT_ID: Cell<u32> = const { Cell::new(1) };
    static CREATING: Cell<bool> = const { Cell::new(false) };
    static RESTORING: Cell<bool> = const { Cell::new(false) };
    static SUSPEND_ENABLED: Cell<bool> = const { Cell::new(true) };
    static TAB_MODE: Cell<TabMode> = const { Cell::new(TabMode::Hide) };
    static PENDING_POPUPS: RefCell<std::collections::VecDeque<String>> =
        RefCell::new(std::collections::VecDeque::new());
}

const BAR_DIP: f64 = 34.0;

const WM_APP_NEW_TAB: u32 = WindowsAndMessaging::WM_APP + 1;
const WM_APP_CLOSE_TAB: u32 = WindowsAndMessaging::WM_APP + 2;
const WM_APP_CYCLE_TAB: u32 = WindowsAndMessaging::WM_APP + 3;
const WM_APP_SELECT_TAB: u32 = WindowsAndMessaging::WM_APP + 4;
const WM_APP_NEW_TAB_URL: u32 = WindowsAndMessaging::WM_APP + 5;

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

const fn color(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | ((g as u32) << 8) | ((b as u32) << 16))
}

fn scale() -> f64 {
    DPI.with(|d| d.get()) as f64 / 96.0
}

fn bar_h() -> i32 {
    ((BAR_DIP * scale()).round() as i32).max(24)
}

fn tab_display_title(title: &str, url: &str) -> String {
    if !title.trim().is_empty() {
        return title.trim().to_string();
    }
    if url.is_empty() || url.starts_with("data:") {
        return "Nueva pestaña".to_string();
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    rest.split('/').next().unwrap_or(rest).to_string()
}

struct BarLayout {
    tabs: Vec<(i32, i32)>,
    plus: (i32, i32),
    close_w: i32,
}

fn compute_layout(width: i32, n: usize) -> BarLayout {
    let s = scale();
    let pad = (6.0 * s) as i32;
    let plus_w = (36.0 * s) as i32;
    let close_w = (28.0 * s) as i32;
    let avail = (width - pad * 2 - plus_w).max(0);
    let max_w = (232.0 * s) as i32;
    let tab_w = if n == 0 {
        0
    } else {
        (avail / n as i32).min(max_w)
    };
    let mut tabs = Vec::with_capacity(n);
    let mut x = pad;
    for _ in 0..n {
        tabs.push((x, x + tab_w));
        x += tab_w;
    }
    let plus = (x, x + plus_w);
    BarLayout {
        tabs,
        plus,
        close_w,
    }
}

fn invalidate_bar(hwnd: HWND) {
    let mut cr = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut cr);
    }
    let bar = RECT {
        left: 0,
        top: 0,
        right: cr.right,
        bottom: bar_h(),
    };
    unsafe {
        let _ = InvalidateRect(Some(hwnd), Some(&bar), false);
    }
}

fn active_index() -> usize {
    ACTIVE.with(|a| a.get())
}

fn active_tab_id() -> Option<u32> {
    let idx = active_index();
    TABS.with(|t| t.borrow().get(idx).map(|tab| tab.id))
}

struct TabSnap {
    id: u32,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    activated: bool,
    suspended: bool,
    discarded: bool,
}

fn webview_is_suspended(webview: &ICoreWebView2) -> bool {
    match webview.cast::<ICoreWebView2_3>() {
        Ok(wv3) => {
            let mut b = BOOL(0);
            match unsafe { wv3.IsSuspended(&mut b) } {
                Ok(()) => b.as_bool(),
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

fn set_memory_level(id: u32, webview: &ICoreWebView2, low: bool) {
    let want = if low { "LOW" } else { "NORMAL" };
    match webview.cast::<ICoreWebView2_19>() {
        Ok(wv19) => {
            let level = if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            match unsafe { wv19.SetMemoryUsageTargetLevel(level) } {
                Ok(()) => {
                    let mut back = COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL(0);
                    let read = unsafe { wv19.MemoryUsageTargetLevel(&mut back) }
                        .map(|_| back.0)
                        .unwrap_or(-1);
                    log(&format!("MEM_LEVEL [t{id}] {want} readback={read}"));
                }
                Err(e) => log(&format!("MEM_LEVEL_ERR [t{id}] {want} {e}")),
            }
        }
        Err(_) => log(&format!("MEM_LEVEL_UNAVAILABLE [t{id}]")),
    }
}

fn suspend_tab(id: u32, webview: &ICoreWebView2) -> bool {
    if webview_is_suspended(webview) {
        return true;
    }
    let Ok(wv3) = webview.cast::<ICoreWebView2_3>() else {
        log(&format!("SUSPEND_UNSUPPORTED [t{id}]"));
        return false;
    };
    set_memory_level(id, webview, true);
    let wv3_for_op = wv3.clone();
    let res = TrySuspendCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            wv3_for_op
                .TrySuspend(&handler)
                .map_err(webview2_com::Error::WindowsError)
        }),
        Box::new(move |error_code, completed| -> windows::core::Result<()> {
            error_code?;
            log(&format!("SUSPEND_DONE [t{id}] completed={completed}"));
            Ok(())
        }),
    );
    match res {
        Ok(()) => {
            let now = webview_is_suspended(webview);
            log(&format!("SUSPEND [t{id}] suspended={now}"));
            now
        }
        Err(e) => {
            log(&format!("SUSPEND_ERR [t{id}] {e}"));
            false
        }
    }
}

fn resume_tab(id: u32, webview: &ICoreWebView2) {
    if !webview_is_suspended(webview) {
        return;
    }
    match webview.cast::<ICoreWebView2_3>() {
        Ok(wv3) => match unsafe { wv3.Resume() } {
            Ok(()) => log(&format!(
                "RESUME [t{id}] suspended_after={}",
                webview_is_suspended(webview)
            )),
            Err(e) => log(&format!("RESUME_ERR [t{id}] {e}")),
        },
        Err(e) => log(&format!("RESUME_UNSUPPORTED [t{id}] {e}")),
    }
}

fn mark_tab_state(id: u32, activated: Option<bool>, suspended: Option<bool>) {
    TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == id) {
            if let Some(a) = activated {
                tab.activated = a;
            }
            if let Some(s) = suspended {
                tab.suspended = s;
            }
        }
    });
}

fn discard_tab(id: u32, why: &str) -> bool {
    let taken = TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == id) {
            if tab.controller.is_none() {
                None
            } else {
                let ctrl = tab.controller.take();
                let wv = tab.webview.take();
                tab.suspended = false;
                tab.discarded = true;
                Some((ctrl, wv))
            }
        } else {
            None
        }
    });
    let Some((ctrl, _wv)) = taken else {
        return false;
    };
    if let Some(ctrl) = ctrl {
        unsafe {
            let _ = ctrl.Close();
        }
    }
    log(&format!("DISCARD [t{id}] {why}"));
    true
}

fn build_tab_webview(
    hwnd: HWND,
    id: u32,
    env: &ICoreWebView2Environment,
) -> PocResult<(ICoreWebView2Controller, ICoreWebView2)> {
    let controller = {
        let (tx, rx) = mpsc::channel();
        let env2 = env.clone();
        CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| unsafe {
                env2.CreateCoreWebView2Controller(hwnd, &handler)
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
    let webview = unsafe { controller.CoreWebView2()? };
    setup_tab_handlers(hwnd, id, &controller, &webview, env)?;
    Ok((controller, webview))
}

fn restore_tab(hwnd: HWND, id: u32) -> PocResult<()> {
    let env = ENVIRONMENT
        .with(|e| e.borrow().clone())
        .ok_or("sin ICoreWebView2Environment")?;
    let (saved_url, saved_title) = TABS.with(|t| {
        t.borrow()
            .iter()
            .find(|tab| tab.id == id)
            .map(|tab| (tab.url.clone(), tab.title.clone()))
            .unwrap_or_default()
    });
    let target = if saved_url.is_empty() {
        START_PAGE.with(|s| s.borrow().clone())
    } else {
        saved_url
    };
    log(&format!("TAB_RESTORE [t{id}] url={}", short_url(&target)));
    let (controller, webview) = build_tab_webview(hwnd, id, &env)?;
    TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == id) {
            tab.controller = Some(controller);
            tab.webview = Some(webview.clone());
            if !saved_title.is_empty() {
                tab.title = saved_title.clone();
            }
            tab.discarded = false;
            tab.suspended = false;
        }
    });
    let target_wide = wide(&target);
    log(&format!("NAVIGATE [t{id}] {}", short_url(&target)));
    unsafe { webview.Navigate(PCWSTR(target_wide.as_ptr()))? };
    log(&format!("TAB_RESTORED [t{id}] url={}", short_url(&target)));
    Ok(())
}

fn apply_layout(hwnd: HWND, manage_lifecycle: bool) {
    let mut cr = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut cr);
    }
    let w = cr.right - cr.left;
    let h = cr.bottom - cr.top;
    let bar = bar_h();
    let bounds = RECT {
        left: 0,
        top: bar,
        right: w,
        bottom: h.max(bar),
    };
    let active = active_index();
    let mode = TAB_MODE.with(|m| m.get());
    let suspend_managed =
        manage_lifecycle && mode == TabMode::Hide && SUSPEND_ENABLED.with(|s| s.get());
    let discard_managed = manage_lifecycle && mode == TabMode::Discard;

    if discard_managed {
        let active_needs_restore = TABS.with(|t| {
            t.borrow()
                .get(active)
                .map(|tab| tab.controller.is_none())
                .unwrap_or(false)
        });
        if active_needs_restore && !RESTORING.with(|r| r.get()) {
            RESTORING.with(|r| r.set(true));
            let res = restore_tab(hwnd, {
                let idx = active_index();
                TABS.with(|t| t.borrow().get(idx).map(|tab| tab.id).unwrap_or(0))
            });
            RESTORING.with(|r| r.set(false));
            if let Err(e) = res {
                log(&format!("RESTORE_ERROR {e}"));
            }
        }
    }

    let snapshot: Vec<TabSnap> = TABS.with(|t| {
        t.borrow()
            .iter()
            .map(|tab| TabSnap {
                id: tab.id,
                controller: tab.controller.clone(),
                webview: tab.webview.clone(),
                activated: tab.activated,
                suspended: tab.suspended,
                discarded: tab.discarded,
            })
            .collect()
    });

    // 1) Pestaña activa: reanudar/mostrar antes de tocar las ocultas.
    if let Some(tab) = snapshot.get(active) {
        if let (Some(controller), Some(webview)) = (&tab.controller, &tab.webview) {
            if suspend_managed {
                let was = tab.suspended || webview_is_suspended(webview);
                if was {
                    resume_tab(tab.id, webview);
                }
                if was || tab.activated {
                    set_memory_level(tab.id, webview, false);
                }
            }
            if suspend_managed || discard_managed {
                mark_tab_state(tab.id, Some(true), Some(false));
            }
            unsafe {
                let _ = controller.SetBounds(bounds);
                let _ = controller.SetIsVisible(true);
            }
        }
    }

    // 2) Pestañas ocultas: ocultar y suspender o descartar según modo.
    for (i, tab) in snapshot.iter().enumerate() {
        if i == active {
            continue;
        }
        if let (Some(controller), Some(webview)) = (&tab.controller, &tab.webview) {
            unsafe {
                let _ = controller.SetBounds(bounds);
                let _ = controller.SetIsVisible(false);
            }
            if suspend_managed && tab.activated && !tab.suspended {
                if suspend_tab(tab.id, webview) {
                    mark_tab_state(tab.id, None, Some(true));
                }
            } else if discard_managed && tab.activated && !tab.discarded {
                discard_tab(tab.id, "oculta");
            }
        }
    }
}

fn focus_controller() {
    let idx = active_index();
    let ctrl = TABS.with(|t| {
        t.borrow()
            .get(idx)
            .and_then(|tab| tab.controller.clone())
    });
    if let Some(c) = ctrl {
        unsafe {
            let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
}

fn focus_active() {
    if let Some(hwnd) = MAIN_HWND.with(|h| h.get()) {
        unsafe {
            let _ = SetFocus(Some(hwnd));
        }
    }
    focus_controller();
}

fn update_window_title(hwnd: HWND) {
    let title = TABS.with(|t| {
        let tabs = t.borrow();
        let idx = active_index();
        if let Some(tab) = tabs.get(idx) {
            let count = tabs.len();
            let disp = tab_display_title(&tab.title, &tab.url);
            if count > 1 {
                format!("{disp} - Jupiter Rust (WebView2 PoC) [{}/{count}]", idx + 1)
            } else {
                format!("{disp} - Jupiter Rust (WebView2 PoC)")
            }
        } else {
            "Jupiter Rust · WebView2 PoC".to_string()
        }
    });
    let w = wide(&title);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
    }
}

unsafe fn draw_ui_text(hdc: HDC, text: &str, rect: &mut RECT, fmt: DRAW_TEXT_FORMAT) {
    let mut w = wide(text);
    let len = w.len().saturating_sub(1);
    let _ = unsafe { DrawTextW(hdc, &mut w[..len], rect, fmt) };
}

fn paint_tabs(hwnd: HWND) {
    let active = active_index();
    let n = TABS.with(|t| t.borrow().len());
    let tabs_data: Vec<(u32, String)> = TABS.with(|t| {
        t.borrow()
            .iter()
            .map(|tab| (tab.id, tab_display_title(&tab.title, &tab.url)))
            .collect()
    });
    let mut cr = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut cr);
    }
    let width = cr.right - cr.left;
    let height = cr.bottom - cr.top;
    let bar = bar_h();
    let s = scale();
    let layout = compute_layout(width, n);

    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc: HDC = BeginPaint(hwnd, &mut ps);
        if hdc.0.is_null() {
            return;
        }
        let bg = CreateSolidBrush(color(13, 15, 22));
        let bar_rect = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: bar,
        };
        FillRect(hdc, &bar_rect, bg);
        let content_bg = CreateSolidBrush(color(11, 13, 18));
        let content_rect = RECT {
            left: 0,
            top: bar,
            right: width,
            bottom: height,
        };
        FillRect(hdc, &content_rect, content_bg);
        let _ = DeleteObject(HGDIOBJ(bg.0));
        let _ = DeleteObject(HGDIOBJ(content_bg.0));

        let font: HFONT = CreateFontW(
            -((13.0 * s).round() as i32),
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | VARIABLE_PITCH.0) as u32,
            w!("Segoe UI Variable Text"),
        );
        let old_font = SelectObject(hdc, HGDIOBJ(font.0));
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetBkColor(hdc, color(13, 15, 22));

        for (i, (x0, x1)) in layout.tabs.iter().enumerate() {
            let is_active = i == active;
            let fill = CreateSolidBrush(if is_active {
                color(34, 39, 55)
            } else {
                color(18, 21, 31)
            });
            let tab_rect = RECT {
                left: *x0,
                top: 0,
                right: *x1,
                bottom: bar,
            };
            FillRect(hdc, &tab_rect, fill);
            let _ = DeleteObject(HGDIOBJ(fill.0));
            if is_active {
                let accent = CreateSolidBrush(color(124, 108, 255));
                let accent_rect = RECT {
                    left: *x0,
                    top: bar - (3.0 * s).round() as i32,
                    right: *x1,
                    bottom: bar,
                };
                FillRect(hdc, &accent_rect, accent);
                let _ = DeleteObject(HGDIOBJ(accent.0));
            }
            let (_, title) = &tabs_data[i];
            let label = format!("  {title}");
            let mut tr = RECT {
                left: *x0 + (4.0 * s) as i32,
                top: 0,
                right: *x1 - layout.close_w,
                bottom: bar,
            };
            let _ = SetTextColor(
                hdc,
                if is_active {
                    color(238, 241, 247)
                } else {
                    color(142, 150, 172)
                },
            );
            draw_ui_text(
                hdc,
                &label,
                &mut tr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            let mut cr_close = RECT {
                left: *x1 - layout.close_w,
                top: 0,
                right: *x1,
                bottom: bar,
            };
            let _ = SetTextColor(
                hdc,
                if is_active {
                    color(214, 220, 235)
                } else {
                    color(112, 120, 142)
                },
            );
            draw_ui_text(
                hdc,
                "×",
                &mut cr_close,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        if n > 0 {
            let mut plus_rect = RECT {
                left: layout.plus.0,
                top: 0,
                right: layout.plus.1,
                bottom: bar,
            };
            let _ = SetTextColor(hdc, color(176, 184, 206));
            draw_ui_text(
                hdc,
                "+",
                &mut plus_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        let _ = SelectObject(hdc, old_font);
        let _ = DeleteObject(HGDIOBJ(font.0));
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WindowsAndMessaging::WM_SIZE => {
            apply_layout(hwnd, false);
            invalidate_bar(hwnd);
            LRESULT(0)
        }
        WindowsAndMessaging::WM_SETFOCUS => {
            focus_controller();
            LRESULT(0)
        }
        WindowsAndMessaging::WM_PAINT => {
            paint_tabs(hwnd);
            LRESULT(0)
        }
        WindowsAndMessaging::WM_ERASEBKGND => LRESULT(1),
        WindowsAndMessaging::WM_LBUTTONDOWN => {
            let x = (l_param.0 & 0xFFFF) as u16 as i16 as i32;
            let y = ((l_param.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            handle_bar_click(hwnd, x, y);
            LRESULT(0)
        }
        WindowsAndMessaging::WM_CLOSE => {
            let _ = unsafe { DestroyWindow(hwnd) };
            LRESULT(0)
        }
        WindowsAndMessaging::WM_DESTROY => {
            close_all_tabs();
            ENVIRONMENT.with(|e| {
                let _ = e.borrow_mut().take();
            });
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        WM_APP_NEW_TAB => {
            let start = START_PAGE.with(|s| s.borrow().clone());
            if let Err(e) = new_tab_flow(hwnd, Some(start), true) {
                log(&format!("ERROR new tab: {e}"));
            }
            LRESULT(0)
        }
        WM_APP_CLOSE_TAB => {
            close_tab(hwnd, w_param.0);
            LRESULT(0)
        }
        WM_APP_CYCLE_TAB => {
            let dir = if w_param.0 == usize::MAX { -1 } else { 1 };
            cycle_tab(hwnd, dir);
            LRESULT(0)
        }
        WM_APP_SELECT_TAB => {
            select_tab(hwnd, w_param.0, "msg");
            LRESULT(0)
        }
        WM_APP_NEW_TAB_URL => {
            let url = PENDING_POPUPS.with(|q| q.borrow_mut().pop_front());
            if let Some(url) = url {
                log(&format!("POPUP_OPEN_TAB {}", short_url(&url)));
                if let Err(e) = new_tab_flow(hwnd, Some(url), true) {
                    log(&format!("ERROR popup tab: {e}"));
                }
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

fn handle_bar_click(hwnd: HWND, x: i32, y: i32) {
    if y >= bar_h() {
        return;
    }
    let mut cr = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut cr);
    }
    let width = cr.right - cr.left;
    let n = TABS.with(|t| t.borrow().len());
    let layout = compute_layout(width, n);
    if x >= layout.plus.0 && x < layout.plus.1 {
        log("CLICK plus new tab");
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_APP_NEW_TAB, WPARAM(0), LPARAM(0));
        }
        return;
    }
    for (i, (x0, x1)) in layout.tabs.iter().enumerate() {
        if x >= *x0 && x < *x1 {
            if x >= x1 - layout.close_w {
                log(&format!("CLICK close tab idx={i}"));
                unsafe {
                    let _ = PostMessageW(Some(hwnd), WM_APP_CLOSE_TAB, WPARAM(i), LPARAM(0));
                }
            } else {
                log(&format!("CLICK tab idx={i}"));
                unsafe {
                    let _ = PostMessageW(Some(hwnd), WM_APP_SELECT_TAB, WPARAM(i), LPARAM(0));
                }
            }
            return;
        }
        if x < *x0 {
            break;
        }
    }
}

fn close_all_tabs() {
    let tabs: Vec<Tab> = TABS.with(|t| t.borrow_mut().drain(..).collect());
    for tab in tabs {
        if let Some(controller) = tab.controller {
            unsafe {
                let _ = controller.Close();
            }
        }
    }
    ACTIVE.with(|a| a.set(0));
}

fn select_tab(hwnd: HWND, idx: usize, why: &str) {
    let len = TABS.with(|t| t.borrow().len());
    if len == 0 {
        return;
    }
    let idx = idx.min(len - 1);
    let prev = active_index();
    ACTIVE.with(|a| a.set(idx));
    apply_layout(hwnd, true);
    focus_active();
    update_window_title(hwnd);
    invalidate_bar(hwnd);
    let id = active_tab_id().unwrap_or(0);
    log(&format!(
        "TAB_SELECT [t{id}] {}/{} {} {}",
        idx + 1,
        len,
        if prev == idx { "mismo" } else { "cambio" },
        why
    ));
}

fn cycle_tab(hwnd: HWND, dir: i32) {
    let len = TABS.with(|t| t.borrow().len());
    if len == 0 {
        return;
    }
    let cur = active_index() as i32;
    let next = (cur + dir).rem_euclid(len as i32) as usize;
    select_tab(hwnd, next, if dir < 0 { "Ctrl+Shift+Tab" } else { "Ctrl+Tab" });
}

fn close_tab(hwnd: HWND, idx: usize) {
    let removed = TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        if idx < tabs.len() {
            Some(tabs.remove(idx))
        } else {
            None
        }
    });
    let Some(tab) = removed else { return };
    let len_after = TABS.with(|t| t.borrow().len());
    let active_before = active_index();
    let new_active = if len_after == 0 {
        0
    } else if idx < active_before {
        active_before - 1
    } else if idx == active_before {
        active_before.min(len_after - 1)
    } else {
        active_before
    };
    ACTIVE.with(|a| a.set(new_active));
    if let Some(controller) = tab.controller {
        unsafe {
            let _ = controller.Close();
        }
    }
    log(&format!(
        "TAB_CLOSE [t{}] idx={idx} restan={len_after}",
        tab.id
    ));
    if len_after == 0 {
        log("LAST_TAB_CLOSED");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        return;
    }
    apply_layout(hwnd, true);
    focus_active();
    update_window_title(hwnd);
    invalidate_bar(hwnd);
}

fn update_tab_title(id: u32, title: &str) -> bool {
    let is_active = TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        let idx = active_index();
        for (i, tab) in tabs.iter_mut().enumerate() {
            if tab.id == id {
                tab.title = title.to_string();
                return i == idx;
            }
        }
        false
    });
    is_active
}

fn update_tab_url(id: u32, url: &str) {
    TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        for tab in tabs.iter_mut() {
            if tab.id == id {
                tab.url = url.to_string();
                break;
            }
        }
    });
}

fn new_tab_flow(hwnd: HWND, url: Option<String>, activate: bool) -> PocResult<()> {
    if CREATING.with(|c| c.replace(true)) {
        log("TAB_BUSY");
        return Ok(());
    }
    let res = create_tab(hwnd, url, activate);
    CREATING.with(|c| c.set(false));
    res
}

fn create_tab(hwnd: HWND, url: Option<String>, activate: bool) -> PocResult<()> {
    let env = ENVIRONMENT
        .with(|e| e.borrow().clone())
        .ok_or("sin ICoreWebView2Environment")?;
    let target = url.unwrap_or_else(|| START_PAGE.with(|s| s.borrow().clone()));
    let id = NEXT_ID.with(|n| {
        let v = n.get();
        n.set(v.saturating_add(1));
        v
    });
    log(&format!("TAB_CREATE [t{id}] url={}", short_url(&target)));

    let (controller, webview) = build_tab_webview(hwnd, id, &env)?;

    let tab = Tab {
        id,
        controller: Some(controller),
        webview: Some(webview.clone()),
        title: String::new(),
        url: target.clone(),
        activated: false,
        suspended: false,
        discarded: false,
    };
    let idx = TABS.with(|t| {
        let mut tabs = t.borrow_mut();
        tabs.push(tab);
        tabs.len() - 1
    });
    if activate {
        ACTIVE.with(|a| a.set(idx));
    }
    apply_layout(hwnd, activate);
    if activate {
        focus_active();
        update_window_title(hwnd);
    }
    invalidate_bar(hwnd);
    let total = TABS.with(|t| t.borrow().len());
    log(&format!(
        "TAB_READY [t{id}] idx={idx} activa={activate} total={total} viewport={}x{}",
        {
            let mut cr = RECT::default();
            unsafe {
                let _ = GetClientRect(hwnd, &mut cr);
            }
            cr.right - cr.left
        },
        {
            let mut cr = RECT::default();
            unsafe {
                let _ = GetClientRect(hwnd, &mut cr);
            }
            (cr.bottom - cr.top) - bar_h()
        }
    ));

    let target_wide = wide(&target);
    log(&format!("NAVIGATE [t{id}] {}", short_url(&target)));
    unsafe { webview.Navigate(PCWSTR(target_wide.as_ptr()))? };
    Ok(())
}

fn setup_tab_handlers(
    hwnd: HWND,
    id: u32,
    controller: &ICoreWebView2Controller,
    webview: &ICoreWebView2,
    env: &ICoreWebView2Environment,
) -> PocResult<()> {
    let mut token = 0i64;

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
    log(&format!("INIT_SCRIPT_READY [t{id}]"));

    let title_handler = DocumentTitleChangedEventHandler::create(Box::new(move |sender, _args| {
        if let Some(wv) = sender {
            let mut ptr = PWSTR::null();
            if unsafe { wv.DocumentTitle(&mut ptr) }.is_ok() {
                let title = take_pwstr(ptr);
                if !title.is_empty() {
                    let is_active = update_tab_title(id, &title);
                    log(&format!("TITLE [t{id}] {}", short_url(&title)));
                    if is_active {
                        update_window_title(hwnd);
                    }
                    invalidate_bar(hwnd);
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_DocumentTitleChanged(&title_handler, &mut token)? };

    let start_handler = NavigationStartingEventHandler::create(Box::new(move |_sender, args| {
        if let Some(args) = args {
            let mut ptr = PWSTR::null();
            if unsafe { args.Uri(&mut ptr) }.is_ok() {
                let uri = take_pwstr(ptr);
                update_tab_url(id, &uri);
                log(&format!("NAV_START [t{id}] {}", short_url(&uri)));
                invalidate_bar(hwnd);
            }
        }
        Ok(())
    }));
    unsafe { webview.add_NavigationStarting(&start_handler, &mut token)? };

    let source_handler = SourceChangedEventHandler::create(Box::new(move |sender, _args| {
        if let Some(wv) = sender {
            let mut ptr = PWSTR::null();
            if unsafe { wv.Source(&mut ptr) }.is_ok() {
                let uri = take_pwstr(ptr);
                if !uri.is_empty() {
                    update_tab_url(id, &uri);
                    log(&format!("SOURCE [t{id}] {}", short_url(&uri)));
                    invalidate_bar(hwnd);
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_SourceChanged(&source_handler, &mut token)? };

    let completed_handler = NavigationCompletedEventHandler::create(Box::new(move |_sender, args| {
        let mut ok = false;
        if let Some(args) = args {
            let mut b = BOOL(0);
            if unsafe { args.IsSuccess(&mut b) }.is_ok() {
                ok = b.as_bool();
            }
        }
        log(&format!("NAV_DONE [t{id}] success={ok}"));
        Ok(())
    }));
    unsafe { webview.add_NavigationCompleted(&completed_handler, &mut token)? };

    let popup_handler = NewWindowRequestedEventHandler::create(Box::new(move |_sender, args| {
        if let Some(args) = args {
            let mut ptr = PWSTR::null();
            if unsafe { args.Uri(&mut ptr) }.is_ok() {
                let uri = take_pwstr(ptr);
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("POPUP_NEW_TAB [t{id}] {}", short_url(&uri)));
                PENDING_POPUPS.with(|q| q.borrow_mut().push_back(uri));
                unsafe {
                    let _ = PostMessageW(Some(hwnd), WM_APP_NEW_TAB_URL, WPARAM(0), LPARAM(0));
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_NewWindowRequested(&popup_handler, &mut token)? };

    // Bloqueo de recursos (equivalente mínimo a Escudos): responde 403 a anuncios locales
    // y dominios de anuncios conocidos sin salir a la red.
    let env_for_block = env.clone();
    unsafe {
        webview.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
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
                                log(&format!("BLOCKED [t{id}] {}", short_url(&uri)));
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }));
    unsafe { webview.add_WebResourceRequested(&block_handler, &mut token)? };
    log(&format!("BLOCKER_READY [t{id}]"));

    // Atajos propios: Ctrl+T (nueva), Ctrl+W (cerrar), Ctrl+Tab / Ctrl+Shift+Tab,
    // Ctrl+1..9 (seleccionar), F5/Ctrl+R (recargar), Alt+←/→, F12 (DevTools).
    let accel_wv = webview.clone();
    let accel_handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_sender, args| {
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
        let ctrl = unsafe { GetKeyState(0x11) } < 0;
        let shift = unsafe { GetKeyState(0x10) } < 0;

        if ctrl && !alt {
            match vk {
                0x54 => {
                    let _ = unsafe { args.SetHandled(true) };
                    log("KEY Ctrl+T new tab");
                    unsafe {
                        let _ = PostMessageW(Some(hwnd), WM_APP_NEW_TAB, WPARAM(0), LPARAM(0));
                    }
                    return Ok(());
                }
                0x57 => {
                    let _ = unsafe { args.SetHandled(true) };
                    let idx = active_index();
                    log(&format!("KEY Ctrl+W close tab idx={idx}"));
                    unsafe {
                        let _ = PostMessageW(
                            Some(hwnd),
                            WM_APP_CLOSE_TAB,
                            WPARAM(idx),
                            LPARAM(0),
                        );
                    }
                    return Ok(());
                }
                0x09 => {
                    let _ = unsafe { args.SetHandled(true) };
                    log(if shift {
                        "KEY Ctrl+Shift+Tab prev tab"
                    } else {
                        "KEY Ctrl+Tab next tab"
                    });
                    unsafe {
                        let _ = PostMessageW(
                            Some(hwnd),
                            WM_APP_CYCLE_TAB,
                            WPARAM(if shift { usize::MAX } else { 1 }),
                            LPARAM(0),
                        );
                    }
                    return Ok(());
                }
                0x31..=0x39 => {
                    let _ = unsafe { args.SetHandled(true) };
                    let len = TABS.with(|t| t.borrow().len());
                    if len > 0 {
                        let idx = if vk == 0x39 {
                            len - 1
                        } else {
                            (vk - 0x31) as usize
                        };
                        log(&format!("KEY Ctrl+{} select idx={idx}", vk - 0x30));
                        unsafe {
                            let _ = PostMessageW(
                                Some(hwnd),
                                WM_APP_SELECT_TAB,
                                WPARAM(idx),
                                LPARAM(0),
                            );
                        }
                    }
                    return Ok(());
                }
                0x52 => {
                    let _ = unsafe { accel_wv.Reload() };
                    let _ = unsafe { args.SetHandled(true) };
                    log(&format!("KEY Ctrl+R reload [t{id}]"));
                    return Ok(());
                }
                _ => {}
            }
        }

        match vk {
            0x74 => {
                let _ = unsafe { accel_wv.Reload() };
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("KEY F5 reload [t{id}]"));
            }
            0x25 if alt => {
                let _ = unsafe { accel_wv.GoBack() };
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("KEY Alt+Left back [t{id}]"));
            }
            0x27 if alt => {
                let _ = unsafe { accel_wv.GoForward() };
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("KEY Alt+Right forward [t{id}]"));
            }
            0x7B => {
                let _ = unsafe { accel_wv.OpenDevToolsWindow() };
                let _ = unsafe { args.SetHandled(true) };
                log(&format!("KEY F12 devtools [t{id}]"));
            }
            _ => {}
        }
        Ok(())
    }));
    unsafe { controller.add_AcceleratorKeyPressed(&accel_handler, &mut token)? };
    Ok(())
}

type PocResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> PocResult<()> {
    let args: Vec<String> = env::args().collect();
    let mut url_arg: Option<String> = None;
    let mut extra_tabs: Vec<String> = Vec::new();
    let mut user_data_arg: Option<String> = None;
    let mut log_arg: Option<String> = None;
    let mut tab_mode_arg: Option<String> = None;
    let mut no_suspend = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--no-suspend" => {
                no_suspend = true;
            }
            "--tab-mode" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    tab_mode_arg = Some(v.clone());
                }
            }
            "--url" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    url_arg = Some(v.clone());
                }
            }
            "--tab" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    extra_tabs.push(v.clone());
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
    if no_suspend {
        SUSPEND_ENABLED.with(|s| s.set(false));
    }
    let mode = if tab_mode_arg.as_deref() == Some("discard") {
        TabMode::Discard
    } else {
        TabMode::Hide
    };
    TAB_MODE.with(|m| m.set(mode));
    if let Some(m) = tab_mode_arg.as_deref() {
        if m != "hide" && m != "discard" {
            log(&format!("TAB_MODE_INVALID {m} (se usa hide)"));
        }
    }
    log(&format!(
        "TAB_MODE mode={} SUSPEND_SETTING enabled={}",
        if mode == TabMode::Discard {
            "discard"
        } else {
            "hide"
        },
        SUSPEND_ENABLED.with(|s| s.get())
    ));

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

    let start_page = html_data_url(START_HTML);
    START_PAGE.with(|s| *s.borrow_mut() = start_page);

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
    MAIN_HWND.with(|h| h.set(Some(hwnd)));

    let dpi = {
        let d = unsafe { HiDpi::GetDpiForWindow(hwnd) };
        if d == 0 { 96 } else { d }
    };
    DPI.with(|d| d.set(dpi));
    log(&format!("DPI dpi={dpi} bar_h={}", bar_h()));

    // Ajustar el área cliente a 1266×754 DIP (1582×942 físicos a 125 %) de página, el mismo
    // viewport que la ventana CEF de Jupiter a 1280×860, más la altura de la barra de
    // pestañas para que el área de página siga siendo comparable.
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
                942 + bar_h() + extra_h,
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
    ENVIRONMENT.with(|e| *e.borrow_mut() = Some(environment));
    log("ENV_READY");

    let target = url_arg.unwrap_or_else(|| START_PAGE.with(|s| s.borrow().clone()));
    new_tab_flow(hwnd, Some(target), true)?;
    for extra in extra_tabs {
        if let Err(e) = new_tab_flow(hwnd, Some(extra), false) {
            log(&format!("ERROR extra tab: {e}"));
        }
    }

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
    }
    focus_active();
    update_window_title(hwnd);
    invalidate_bar(hwnd);
    log(&format!(
        "WINDOW_SHOWN tabs={}",
        TABS.with(|t| t.borrow().len())
    ));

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
    close_all_tabs();
    log("EXIT");
    Ok(())
}
