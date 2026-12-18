//! Integración mínima de CEF en modo windowless (OSR) para el spike egui 0.38.
//!
//! CEF corre con `multi_threaded_message_loop=1` (hilo UI propio) y pinta en un buffer
//! BGRA que compartimos con egui por `Arc<Mutex<OsrState>>`. Al llegar un frame se llama
//! `egui::Context::request_repaint()`; el resto del tiempo la UI de egui puede dormir.

use std::sync::{Arc, Mutex};

use cef::*;
use eframe::egui;

pub type Shared = Arc<Mutex<OsrState>>;

pub struct OsrState {
    pub browser: Option<Browser>,
    pub frame_rgba: Vec<u8>,
    pub frame_w: u32,
    pub frame_h: u32,
    pub frame_seq: u64,
    pub painted_frames: u64,
    pub view_w: i32,
    pub view_h: i32,
    pub scale: f32,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub closed: bool,
    pub ctx: Option<egui::Context>,
}

pub fn new_shared() -> Shared {
    Arc::new(Mutex::new(OsrState {
        browser: None,
        frame_rgba: Vec::new(),
        frame_w: 0,
        frame_h: 0,
        frame_seq: 0,
        painted_frames: 0,
        view_w: 1240,
        view_h: 700,
        scale: 1.0,
        title: String::new(),
        url: String::new(),
        loading: false,
        closed: false,
        ctx: None,
    }))
}

fn request_repaint(shared: &Shared) {
    let ctx = shared.lock().ok().and_then(|s| s.ctx.clone());
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
}

/// HWND de la ventana eframe (padre para diálogos/monitor de CEF OSR).
#[cfg(target_os = "windows")]
pub fn parent_handle(cc: &eframe::CreationContext<'_>) -> cef::sys::cef_window_handle_t {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = cc.window_handle() else {
        return cef::sys::HWND(std::ptr::null_mut());
    };
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => cef::sys::HWND(h.hwnd.get() as *mut cef::sys::HWND__),
        _ => cef::sys::HWND(std::ptr::null_mut()),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn parent_handle(_cc: &eframe::CreationContext<'_>) -> cef::sys::cef_window_handle_t {
    0
}

wrap_render_handler! {
    struct OsrRenderHandler {
        shared: Shared,
    }
    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            let Ok(s) = self.shared.lock() else { return };
            if let Some(r) = rect {
                *r = Rect {
                    x: 0,
                    y: 0,
                    width: s.view_w.max(1),
                    height: s.view_h.max(1),
                };
            }
        }

        fn screen_info(
            &self,
            _browser: Option<&mut Browser>,
            info: Option<&mut ScreenInfo>,
        ) -> i32 {
            let Ok(s) = self.shared.lock() else { return 0 };
            let Some(info) = info else { return 0 };
            let rect = Rect {
                x: 0,
                y: 0,
                width: s.view_w.max(1),
                height: s.view_h.max(1),
            };
            *info = ScreenInfo {
                device_scale_factor: s.scale.max(1.0),
                depth: 32,
                depth_per_component: 8,
                is_monochrome: 0,
                rect: rect.clone(),
                available_rect: rect,
                ..Default::default()
            };
            1
        }

        fn on_paint(
            &self,
            _browser: Option<&mut Browser>,
            type_: PaintElementType,
            _dirty_rects: Option<&[Rect]>,
            buffer: *const u8,
            width: i32,
            height: i32,
        ) {
            if type_ != PaintElementType::VIEW || buffer.is_null() || width <= 0 || height <= 0 {
                return;
            }
            let len = width as usize * height as usize * 4;
            // SAFETY: CEF garantiza `width * height * 4` bytes BGRA válidos durante OnPaint.
            let data = unsafe { std::slice::from_raw_parts(buffer, len) };
            let Ok(mut s) = self.shared.lock() else { return };
            s.frame_rgba.clear();
            s.frame_rgba.reserve(len);
            // CEF entrega BGRA; egui espera RGBA opaco.
            for px in data.chunks_exact(4) {
                s.frame_rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
            s.frame_w = width as u32;
            s.frame_h = height as u32;
            s.frame_seq = s.frame_seq.wrapping_add(1);
            s.painted_frames = s.painted_frames.wrapping_add(1);
            let ctx = s.ctx.clone();
            drop(s);
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        }
    }
}

wrap_display_handler! {
    struct OsrDisplayHandler {
        shared: Shared,
    }
    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(CefString::to_string).unwrap_or_default();
            if let Ok(mut s) = self.shared.lock() {
                s.title = title;
            }
            request_repaint(&self.shared);
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if let Some(f) = frame {
                if f.is_main() == 0 {
                    return;
                }
            }
            if let Some(url) = url {
                if let Ok(mut s) = self.shared.lock() {
                    s.url = url.to_string();
                }
                request_repaint(&self.shared);
            }
        }
    }
}

wrap_load_handler! {
    struct OsrLoadHandler {
        shared: Shared,
    }
    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: i32,
            _can_go_back: i32,
            _can_go_forward: i32,
        ) {
            if let Ok(mut s) = self.shared.lock() {
                s.loading = is_loading != 0;
            }
            request_repaint(&self.shared);
        }
    }
}

wrap_life_span_handler! {
    struct OsrLifeSpanHandler {
        shared: Shared,
    }
    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            if let (Some(browser), Ok(mut s)) = (browser, self.shared.lock()) {
                s.browser = Some(browser.clone());
            }
            request_repaint(&self.shared);
        }

        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            1
        }

        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let id = browser.as_ref().map(|b| b.identifier());
            if let Ok(mut s) = self.shared.lock() {
                if let Some(b) = s.browser.as_ref() {
                    if Some(b.identifier()) == id {
                        s.browser = None;
                    }
                }
                s.closed = true;
            }
            request_repaint(&self.shared);
        }
    }
}

wrap_client! {
    struct OsrClient {
        shared: Shared,
    }
    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> {
            Some(OsrRenderHandler::new(self.shared.clone()))
        }
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(OsrDisplayHandler::new(self.shared.clone()))
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(OsrLoadHandler::new(self.shared.clone()))
        }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(OsrLifeSpanHandler::new(self.shared.clone()))
        }
    }
}

wrap_browser_process_handler! {
    struct SpikeBrowserProcessHandler;
    impl BrowserProcessHandler {}
}

wrap_render_process_handler! {
    struct SpikeRenderProcessHandler;
    impl RenderProcessHandler {
        fn on_context_created(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            context: Option<&mut V8Context>,
        ) {
            let is_main = frame.as_ref().map(|f| (**f).is_main() != 0).unwrap_or(false);
            if !is_main {
                return;
            }
            let Some(ctx) = context.as_ref() else { return };
            let url = frame
                .as_ref()
                .map(|f| CefString::from(&(**f).url()).to_string())
                .unwrap_or_default();
            if url.contains("youtube.com/") || url.contains("youtube-nocookie.com/") {
                let code = CefString::from(crate::youtube::YT_ADBLOCK_SCRIPT);
                let script_url = CefString::from("jupiter://adblock/youtube.js");
                let mut retval: Option<V8Value> = None;
                let mut exception: Option<V8Exception> = None;
                let _ = ctx.eval(
                    Some(&code),
                    Some(&script_url),
                    0,
                    Some(&mut retval),
                    Some(&mut exception),
                );
            }
        }
    }
}

wrap_app! {
    pub struct SpikeApp;
    impl App {
        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(cmd) = command_line else { return };
            #[cfg(target_os = "windows")]
            append_switch_if_missing(cmd, "disable-direct-composition");
            #[cfg(target_os = "linux")]
            {
                add_enabled_feature(cmd, "AcceleratedVideoDecodeLinuxGL");
                add_enabled_feature(cmd, "VaapiIgnoreDriverChecks");
                append_switch_if_missing(cmd, "ignore-gpu-blocklist");
            }
            add_disabled_feature(cmd, "SpareRendererForSitePerProcess");
            add_disabled_feature(cmd, "AudioServiceOutOfProcess");
            append_switch_if_missing(cmd, "disable-background-networking");
            append_switch_if_missing(cmd, "disable-component-update");
            append_switch_if_missing(cmd, "disable-sync");
            append_switch_if_missing(cmd, "no-pings");
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SpikeBrowserProcessHandler::new())
        }

        fn render_process_handler(&self) -> Option<RenderProcessHandler> {
            Some(SpikeRenderProcessHandler::new())
        }
    }
}

fn append_switch_if_missing(cmd: &CommandLine, name: &str) {
    let cname = CefString::from(name);
    if cmd.has_switch(Some(&cname)) == 0 {
        cmd.append_switch(Some(&cname));
    }
}

fn add_disabled_feature(cmd: &CommandLine, feature: &str) {
    add_feature(cmd, "disable-features", feature);
}

#[allow(dead_code)]
fn add_enabled_feature(cmd: &CommandLine, feature: &str) {
    add_feature(cmd, "enable-features", feature);
}

fn add_feature(cmd: &CommandLine, switch: &str, feature: &str) {
    let name = CefString::from(switch);
    let existing = CefString::from(&cmd.switch_value(Some(&name))).to_string();
    if existing.split(',').any(|f| f == feature) {
        return;
    }
    let combined = if existing.is_empty() {
        feature.to_string()
    } else {
        format!("{existing},{feature}")
    };
    let value = CefString::from(combined.as_str());
    cmd.append_switch_with_value(Some(&name), Some(&value));
}

pub fn create_browser(
    shared: &Shared,
    parent: cef::sys::cef_window_handle_t,
    url: &str,
) -> bool {
    let (w, h) = {
        let Ok(s) = shared.lock() else { return false };
        (s.view_w.max(1), s.view_h.max(1))
    };
    let mut window_info = WindowInfo::default().set_as_windowless(parent);
    window_info.bounds = Rect {
        x: 0,
        y: 0,
        width: w,
        height: h,
    };
    window_info.shared_texture_enabled = 0;

    let settings = BrowserSettings {
        windowless_frame_rate: 60,
        background_color: 0xFF0B0D12,
        ..Default::default()
    };
    let mut client = OsrClient::new(shared.clone());
    let url_c = CefString::from(url);
    browser_host_create_browser(
        Some(&window_info),
        Some(&mut client),
        Some(&url_c),
        Some(&settings),
        None,
        None,
    ) != 0
}

pub fn close_browser(shared: &Shared) {
    let browser = shared.lock().ok().and_then(|s| s.browser.clone());
    if let Some(browser) = browser {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }
}

fn with_browser<F: FnOnce(&Browser)>(shared: &Shared, f: F) {
    let browser = shared.lock().ok().and_then(|s| s.browser.clone());
    if let Some(browser) = browser {
        f(&browser);
    }
}

pub fn navigate(shared: &Shared, url: &str) {
    with_browser(shared, |browser| {
        if let Some(frame) = browser.main_frame() {
            let u = CefString::from(url);
            frame.load_url(Some(&u));
        }
    });
}

pub fn go_back(shared: &Shared) {
    with_browser(shared, |browser| browser.go_back());
}

pub fn go_forward(shared: &Shared) {
    with_browser(shared, |browser| browser.go_forward());
}

pub fn reload(shared: &Shared) {
    with_browser(shared, |browser| browser.reload());
}

pub fn was_resized(shared: &Shared) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            host.was_resized();
        }
    });
}

pub fn set_focus(shared: &Shared, focused: bool) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            host.set_focus(focused as i32);
        }
    });
}

pub fn mouse_move(shared: &Shared, x: i32, y: i32, modifiers: u32, leave: bool) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            host.send_mouse_move_event(
                Some(&MouseEvent { x, y, modifiers }),
                leave as i32,
            );
        }
    });
}

pub fn mouse_click(shared: &Shared, x: i32, y: i32, left: bool, mouse_up: bool) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            host.send_mouse_click_event(
                Some(&MouseEvent {
                    x,
                    y,
                    modifiers: 0,
                }),
                if left {
                    MouseButtonType::LEFT
                } else {
                    MouseButtonType::RIGHT
                },
                mouse_up as i32,
                1,
            );
        }
    });
}

pub fn mouse_wheel(shared: &Shared, x: i32, y: i32, dx: i32, dy: i32) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            host.send_mouse_wheel_event(
                Some(&MouseEvent {
                    x,
                    y,
                    modifiers: 0,
                }),
                dx,
                dy,
            );
        }
    });
}

pub fn key_event(
    shared: &Shared,
    type_: KeyEventType,
    vk: i32,
    character: u16,
    modifiers: u32,
) {
    with_browser(shared, |browser| {
        if let Some(host) = browser.host() {
            let ev = KeyEvent {
                size: std::mem::size_of::<KeyEvent>(),
                type_,
                modifiers,
                windows_key_code: vk,
                native_key_code: vk,
                is_system_key: 0,
                character,
                unmodified_character: character,
                focus_on_editable_field: 1,
            };
            host.send_key_event(Some(&ev));
        }
    });
}
