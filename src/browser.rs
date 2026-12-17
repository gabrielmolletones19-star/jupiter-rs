//! Núcleo del navegador: arranque de la ventana + pestañas y navegación.
//! Todo se ejecuta en el hilo UI de CEF.

use cef::wrapper::message_router::{BrowserSideRouter, MessageRouterBrowserSide, MessageRouterConfig};
use cef::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::client::{ChromeClient, ChromeViewDelegate, MainWindowDelegate, TabBrowserViewDelegate, TabClient};
use crate::router::UiHandler;
use crate::shields::Shields;
use crate::state::{state, AppState, Tab, CHROME_BASE_HEIGHT, ROUTER, START_URL};
use crate::ui_server;

/// Se llama una sola vez cuando CEF ya inicializó el contexto (hilo UI).
pub fn init() {
    // 1. Estado global + escudos
    let shields = Arc::new(Shields::new());
    shields.start_lists_update();
    crate::state::set_state(AppState::new(shields));

    // 2. Message router (IPC JS <-> Rust) y su handler
    let router = <BrowserSideRouter as MessageRouterBrowserSide>::new(MessageRouterConfig::default());
    router.add_handler(Arc::new(UiHandler), false);
    let _ = ROUTER.set(router);

    // 3. Servidor local con la interfaz React empaquetada
    let port = ui_server::start();
    let ui_url = format!("http://127.0.0.1:{port}/index.html");

    // 4. Vista de la interfaz (barra de pestañas + direcciones)
    let (style, chrome_height) = {
        let st = state().lock().unwrap();
        (st.runtime_style, st.chrome_height.clone())
    };
    let mut client = ChromeClient::new();
    let mut delegate = ChromeViewDelegate::new(style, chrome_height);
    let settings = BrowserSettings::default();
    let url = CefString::from(ui_url.as_str());
    let chrome_view = browser_view_create(
        Some(&mut client),
        Some(&url),
        Some(&settings),
        None,
        None,
        Some(&mut delegate),
    )
    .expect("no se pudo crear la vista de la interfaz");
    state().lock().unwrap().chrome_view = Some(chrome_view);

    // 5. Ventana principal (su delegate agrega la vista, la muestra y abre la primera pestaña)
    let mut window_delegate = MainWindowDelegate::new();
    window_create_top_level(Some(&mut window_delegate));
}

/// Crea una pestaña nueva con su propio `BrowserView` (proceso de render propio).
pub fn open_tab(url: String, activate: bool) -> u32 {
    let (tab_id, style, shields) = {
        let mut st = state().lock().unwrap();
        let id = st.next_tab_id;
        st.next_tab_id += 1;
        let style = st.runtime_style;
        let shields = st.shields.clone();
        st.tabs.push(Tab {
            id,
            view: None,
            browser: None,
            title: String::new(),
            url: url.clone(),
            loading: url != "about:blank",
        });
        (id, style, shields)
    };

    let mut client = TabClient::new(tab_id, shields);
    let mut delegate = TabBrowserViewDelegate::new(style);
    let settings = BrowserSettings::default();
    let url_c = CefString::from(url.as_str());
    let view = browser_view_create(
        Some(&mut client),
        Some(&url_c),
        Some(&settings),
        None,
        None,
        Some(&mut delegate),
    );

    let Some(view) = view else {
        let mut st = state().lock().unwrap();
        if let Some(pos) = st.tab_index(tab_id) {
            st.tabs.remove(pos);
        }
        return tab_id;
    };

    let (window, layout) = {
        let mut st = state().lock().unwrap();
        if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.view = Some(view.clone());
        }
        (st.window.clone(), st.layout.clone())
    };

    if let Some(window) = window {
        let mut v = View::from(&view);
        window.add_child_view(Some(&mut v));
        if let Some(layout) = layout {
            layout.set_flex_for_view(Some(&mut v), 1);
        }
        if activate {
            activate_tab(tab_id);
        } else {
            v.set_visible(0);
        }
    }

    tab_id
}

/// Cambia de pestaña activa alternando la visibilidad de los `BrowserView`.
pub fn activate_tab(id: u32) {
    let mut st = state().lock().unwrap();
    let Some(idx) = st.tab_index(id) else { return };

    for (i, tab) in st.tabs.iter().enumerate() {
        if let Some(view) = &tab.view {
            let v = View::from(view);
            v.set_visible(if i == idx { 1 } else { 0 });
        }
    }
    st.active_id = Some(id);

    let title = window_title_for(&st.tabs[idx]);
    if let Some(window) = &st.window {
        window.set_title(Some(&CefString::from(title.as_str())));
    }
    if let Some(browser) = st.tabs[idx].browser.clone() {
        if let Some(host) = browser.host() {
            host.set_focus(1);
        }
    }
}

/// Cierra una pestaña (y su navegador). No cierra la ventana aunque sea la última.
pub fn close_tab(id: u32) {
    let (view, browser, next_id) = {
        let mut st = state().lock().unwrap();
        let Some(pos) = st.tab_index(id) else { return };
        let was_active = st.active_id == Some(id);
        let tab = st.tabs.remove(pos);
        let next = if was_active && !st.tabs.is_empty() {
            let ni = pos.min(st.tabs.len() - 1);
            st.active_id = None;
            Some(st.tabs[ni].id)
        } else {
            None
        };
        (tab.view, tab.browser, next)
    };

    if let Some(view) = view {
        let mut v = View::from(&view);
        let window = state().lock().unwrap().window.clone();
        if let Some(window) = window {
            window.remove_child_view(Some(&mut v));
        }
        v.set_visible(0);
        if let Some(browser) = &browser {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
        }
        // `v` sigue vivo hasta aquí para que CEF no destruya la vista antes de cerrar el navegador.
        drop(v);
    } else if let Some(browser) = &browser {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }

    if let Some(next) = next_id {
        activate_tab(next);
    }
}

/// Cierra todos los navegadores (interfaz + pestañas) al cerrar la ventana.
/// Si no queda ninguno vivo, termina el bucle de mensajes para que el proceso salga.
pub fn close_all_browsers() {
    let (chrome, tabs, count) = {
        let st = state().lock().unwrap();
        let chrome = st.chrome_browser.clone();
        let tabs: Vec<Browser> = st.tabs.iter().filter_map(|t| t.browser.clone()).collect();
        (chrome, tabs, st.browser_count)
    };
    for browser in tabs.into_iter().chain(chrome) {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }
    if count == 0 {
        quit_message_loop();
    }
}

/// Si no quedan pestañas, abre una nueva para no dejar la ventana vacía.
pub fn ensure_tab() {
    let empty = state().lock().unwrap().tabs.is_empty();
    if empty {
        open_tab(START_URL.to_string(), true);
    }
}

fn active_browser() -> Option<Browser> {
    let st = state().lock().unwrap();
    let tab = st.active_tab()?;
    tab.browser
        .clone()
        .or_else(|| tab.view.as_ref().and_then(|v| v.browser()))
}

pub fn navigate_active(url: &str) {
    if let Some(browser) = active_browser() {
        if let Some(frame) = browser.main_frame() {
            let u = CefString::from(url);
            frame.load_url(Some(&u));
        }
    }
}

pub fn active_back() {
    if let Some(browser) = active_browser() {
        browser.go_back();
    }
}

pub fn active_forward() {
    if let Some(browser) = active_browser() {
        browser.go_forward();
    }
}

pub fn active_reload() {
    if let Some(browser) = active_browser() {
        browser.reload();
    }
}

/// Expande o encoge la vista de la interfaz (para el panel de Escudos).
pub fn set_chrome_height(height: i32) {
    let h = height.clamp(CHROME_BASE_HEIGHT, 480);
    let (chrome_view, window) = {
        let st = state().lock().unwrap();
        st.chrome_height.store(h, Ordering::Relaxed);
        (st.chrome_view.clone(), st.window.clone())
    };
    if let Some(cv) = chrome_view {
        let v = View::from(&cv);
        v.invalidate_layout();
    }
    if let Some(w) = window {
        w.invalidate_layout();
    }
}

// ---------------------------------------------------------------------------
// Callbacks desde los handlers de CEF
// ---------------------------------------------------------------------------

fn window_title_for(tab: &Tab) -> String {
    let title = tab.title.trim();
    if title.is_empty() {
        "Jupiter Rust".to_string()
    } else {
        format!("{title} — Jupiter Rust")
    }
}

pub fn update_tab_title(tab_id: u32, title: String) {
    let mut st = state().lock().unwrap();
    let Some(idx) = st.tab_index(tab_id) else { return };
    st.tabs[idx].title = title;
    if st.active_id == Some(tab_id) {
        if let Some(window) = &st.window {
            let full = window_title_for(&st.tabs[idx]);
            window.set_title(Some(&CefString::from(full.as_str())));
        }
    }
}

pub fn update_tab_url(tab_id: u32, url: String) {
    let mut st = state().lock().unwrap();
    if let Some(idx) = st.tab_index(tab_id) {
        st.tabs[idx].url = url;
    }
}

pub fn set_tab_loading(tab_id: u32, loading: bool) {
    let mut st = state().lock().unwrap();
    if let Some(idx) = st.tab_index(tab_id) {
        st.tabs[idx].loading = loading;
    }
}

pub fn tab_browser_created(tab_id: u32, browser: &Browser) {
    let mut st = state().lock().unwrap();
    st.browser_count += 1;
    let browser_id = browser.identifier();
    st.browser_to_tab.insert(browser_id, tab_id);
    if let Some(idx) = st.tab_index(tab_id) {
        st.tabs[idx].browser = Some(browser.clone());
        if st.tabs[idx].url.is_empty() || st.tabs[idx].url == "about:blank" {
            if let Some(frame) = browser.main_frame() {
                let url = CefString::from(&frame.url()).to_string();
                if !url.is_empty() {
                    st.tabs[idx].url = url;
                }
            }
        }
    }
}

pub fn tab_browser_closed(tab_id: u32, browser_id: Option<i32>) {
    let zero = {
        let mut st = state().lock().unwrap();
        if let Some(id) = browser_id {
            st.browser_to_tab.remove(&id);
        }
        if let Some(idx) = st.tab_index(tab_id) {
            st.tabs[idx].browser = None;
        }
        st.browser_count = st.browser_count.saturating_sub(1);
        st.browser_count == 0
    };
    if zero {
        quit_message_loop();
    }
}
