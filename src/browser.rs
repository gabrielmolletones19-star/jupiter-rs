//! Núcleo del navegador: ventana, pestañas y navegación. Todo corre en el hilo UI de CEF.

use cef::*;
use std::sync::Arc;

use crate::client::{MainWindowDelegate, TabBrowserViewDelegate, TabClient};
use crate::native_ui;
use crate::shields::Shields;
use crate::state::{state, AppState, Tab, START_URL};

/// Se llama una sola vez cuando CEF ya inicializó el contexto (hilo UI).
pub fn init() {
    let shields = Arc::new(Shields::new());
    shields.start_lists_update();
    crate::state::set_state(AppState::new(shields));

    // La ventana se construye con widgets nativos en MainWindowDelegate::on_window_created.
    let mut window_delegate = MainWindowDelegate::new();
    window_create_top_level(Some(&mut window_delegate));
}

/// Crea una pestaña nueva con su propio `BrowserView`.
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
            title_btn: None,
            close_btn: None,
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
        drop(st);
        native_ui::refresh_all();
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
            native_ui::refresh_all();
        }
    }

    tab_id
}

/// Cambia de pestaña activa alternando la visibilidad de los `BrowserView`.
pub fn activate_tab(id: u32) {
    {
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
    native_ui::refresh_all();
}

/// Cierra una pestaña (y su navegador). No cierra la ventana aunque sea la última.
pub fn close_tab(id: u32) {
    let (view, browser, next_id) = {
        let mut st = state().lock().unwrap();
        let Some(pos) = st.tab_index(id) else { return };
        let was_active = st.active_id == Some(id);
        let tab = st.tabs.remove(pos);
        // Quitar sus botones de la barra de pestañas antes de soltarlos.
        if let Some(ui) = st.ui.as_ref() {
            if let Some(b) = &tab.title_btn {
                let mut v = View::from(b);
                ui.tabstrip.remove_child_view(Some(&mut v));
            }
            if let Some(b) = &tab.close_btn {
                let mut v = View::from(b);
                ui.tabstrip.remove_child_view(Some(&mut v));
            }
        }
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
        drop(v);
    } else if let Some(browser) = &browser {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }

    if let Some(next) = next_id {
        activate_tab(next);
    }
    native_ui::refresh_all();
}

/// Cierra todos los navegadores (pestañas) al cerrar la ventana.
pub fn close_all_browsers() {
    let (tabs, count) = {
        let st = state().lock().unwrap();
        let tabs: Vec<Browser> = st.tabs.iter().filter_map(|t| t.browser.clone()).collect();
        (tabs, st.browser_count)
    };
    for browser in tabs {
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

/// Texto de la barra de direcciones -> URL (o búsqueda) y navegar la pestaña activa.
pub fn navigate_from_input(text: &str) {
    let url = crate::state::normalize_input(text);
    if !url.is_empty() {
        navigate_active(&url);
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

// ---------------------------------------------------------------------------
// Callbacks desde los handlers de CEF
// ---------------------------------------------------------------------------

fn window_title_for(tab: &Tab) -> String {
    let title = tab.title.trim();
    if title.is_empty() || title == "about:blank" {
        "Jupiter Rust".to_string()
    } else {
        format!("{title} — Jupiter Rust")
    }
}

pub fn update_tab_title(tab_id: u32, title: String) {
    {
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
    native_ui::refresh_tabs();
}

pub fn update_tab_url(tab_id: u32, url: String) {
    let is_active = {
        let mut st = state().lock().unwrap();
        if let Some(idx) = st.tab_index(tab_id) {
            st.tabs[idx].url = url;
        }
        st.active_id == Some(tab_id)
    };
    if is_active {
        native_ui::refresh_chrome();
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
