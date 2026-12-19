//! Núcleo del navegador: ventana, pestañas, navegación y Memory Saver (paginación de
//! pestañas inactivas a disco). Todo corre en el hilo UI de CEF salvo el ticker.

use cef::*;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::client::{MainWindowDelegate, TabBrowserViewDelegate, TabClient};
use crate::config;
use crate::native_ui;
use crate::shields::Shields;
use crate::state::{AppState, Tab, state};

/// Se llama una sola vez cuando CEF ya inicializó el contexto (hilo UI).
pub fn init() {
    let cfg = config::load();
    let shields = Arc::new(Shields::new(cfg.shields_enabled));
    shields.set_allowlist(&cfg.shields_allowlist);
    shields.set_page_filters(cfg.cosmetic_filters, cfg.scriptlets, cfg.cookie_notices);
    shields.start_lists_update();
    // Limpiar páginas de una sesión anterior (las pestañas no se restauran entre arranques).
    config::clear_pages();
    crate::state::set_state(AppState::new(shields, cfg));
    start_sleep_ticker();

    // La ventana se construye con widgets nativos en MainWindowDelegate::on_window_created.
    let mut window_delegate = MainWindowDelegate::new();
    window_create_top_level(Some(&mut window_delegate));
}

/// Ticker de 5 s en el hilo UI: duerme pestañas inactivas y autoguarda la sesión.
fn start_sleep_ticker() {
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(5));
            let mut task = SleepTick::new();
            post_task(ThreadId::UI, Some(&mut task));
            let mut save = SessionTick::new();
            post_task(ThreadId::UI, Some(&mut save));
        }
    });
}

wrap_task! {
    struct SleepTick {}
    impl Task {
        fn execute(&self) {
            sleep_tick();
            crate::native_ui::refresh_shields_button();
        }
    }
}

wrap_task! {
    struct SessionTick {}
    impl Task {
        fn execute(&self) {
            save_session();
        }
    }
}

/// Último texto de sesión escrito, para no tocar el disco si no cambió nada.
static LAST_SESSION: OnceLock<Mutex<String>> = OnceLock::new();

/// Foto de la sesión actual: pestañas web (no las páginas internas `data:`) y la activa.
pub fn session_snapshot() -> config::Session {
    let st = state().lock().unwrap();
    let mut tabs = Vec::new();
    let mut active = 0;
    for tab in &st.tabs {
        if tab.url.is_empty() || tab.url == "about:blank" || crate::state::is_internal_url(&tab.url)
        {
            continue;
        }
        if st.active_id == Some(tab.id) {
            active = tabs.len();
        }
        tabs.push(config::SessionTab {
            url: tab.url.clone(),
            keep_awake: tab.keep_awake,
        });
    }
    config::Session { active, tabs }
}

/// Guarda la sesión si cambió (llamado cada 5 s y al cerrar la ventana).
pub fn save_session() {
    let session = session_snapshot();
    let text = config::format_session(&session);
    let last = LAST_SESSION.get_or_init(|| Mutex::new(String::new()));
    let Ok(mut last) = last.lock() else {
        return;
    };
    if *last == text {
        return;
    }
    if config::write_session(&session).is_ok() {
        *last = text;
    }
}

/// Crea una pestaña dormida (sin `BrowserView` ni renderer) que cargará su URL al despertar.
fn open_sleeping_tab(url: String, keep_awake: bool) -> u32 {
    let mut st = state().lock().unwrap();
    let id = st.next_tab_id;
    st.next_tab_id += 1;
    st.tabs.push(Tab {
        id,
        view: None,
        browser: None,
        title: crate::state::sleeping_title(&url),
        url,
        loading: false,
        title_btn: None,
        close_btn: None,
        sleeping: true,
        sleep_pending: false,
        sleep_snapshot: None,
        restore_snapshot: None,
        keep_awake,
        media_playing: false,
        last_active: Instant::now(),
        history: Vec::new(),
        history_idx: 0,
        favicon: None,
        favicon_url: String::new(),
        favicon_request: 0,
        favicon_applied: 0,
    });
    id
}

/// Reabre la sesión: todas las pestañas nacen dormidas (sin renderer) y solo se carga
/// la activa; las de fondo despiertan al hacer clic, reduciendo arranque y RAM.
/// Devuelve `false` si no había sesión guardada, para abrir la página de nueva pestaña.
pub fn restore_session() -> bool {
    let Some(session) = config::read_session() else {
        return false;
    };
    let mut restored = Vec::new();
    for saved in &session.tabs {
        if saved.url.trim().is_empty() {
            continue;
        }
        restored.push(open_sleeping_tab(saved.url.clone(), saved.keep_awake));
    }
    if restored.is_empty() {
        return false;
    }
    let active = session.active.min(restored.len() - 1);
    native_ui::refresh_all();
    wake_tab(restored[active]);
    true
}

/// Crea la vista/navegador de una pestaña existente y la deja oculta.
fn attach_view(tab_id: u32, url: &str) -> bool {
    let (style, shields) = {
        let st = state().lock().unwrap();
        (st.runtime_style, st.shields.clone())
    };
    let mut client = TabClient::new(tab_id, shields);
    let mut delegate = TabBrowserViewDelegate::new(style);
    let settings = BrowserSettings::default();
    let url_c = CefString::from(url);
    let view = browser_view_create(
        Some(&mut client),
        Some(&url_c),
        Some(&settings),
        None,
        None,
        Some(&mut delegate),
    );
    let Some(view) = view else { return false };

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
        v.set_visible(0);
        true
    } else {
        false
    }
}

/// Pide en segundo plano el favicon de una pestaña a partir de las URLs de CEF.
/// Deduplica por URL y descarta respuestas que lleguen tras una navegación nueva.
pub fn request_tab_favicon(tab_id: u32, urls: Vec<String>) {
    let (cands, request) = {
        let mut st = state().lock().unwrap();
        let Some(i) = st.tab_index(tab_id) else {
            return;
        };
        let page_url = st.tabs[i].url.clone();
        let cands = crate::favicon::candidates(&urls, &page_url);
        let Some(first) = cands.first().cloned() else {
            return;
        };
        let tab = &mut st.tabs[i];
        if tab.favicon_url == first {
            return;
        }
        tab.favicon_url = first;
        tab.favicon_request += 1;
        (cands, tab.favicon_request)
    };
    std::thread::spawn(move || {
        if let Some(data) = crate::favicon::fetch(&cands) {
            let mut task = FaviconReady::new(tab_id, request, Some(data));
            post_task(ThreadId::UI, Some(&mut task));
        }
    });
}

wrap_task! {
    struct FaviconReady {
        tab_id: u32,
        request: u64,
        data: Option<Arc<crate::favicon::FaviconData>>,
    }
    impl Task {
        fn execute(&self) {
            set_tab_favicon(self.tab_id, self.request, self.data.clone());
        }
    }
}

/// Aplica el favicon descargado (hilo UI) si la pestaña sigue esperando esa petición.
fn set_tab_favicon(tab_id: u32, request: u64, data: Option<Arc<crate::favicon::FaviconData>>) {
    let Some(data) = data else { return };
    let updated = {
        let mut st = state().lock().unwrap();
        let Some(i) = st.tab_index(tab_id) else {
            return;
        };
        if st.tabs[i].favicon_request != request {
            return;
        }
        st.tabs[i].favicon = Some(data);
        true
    };
    if updated {
        native_ui::refresh_tabs();
    }
}

/// Crea una pestaña nueva con su propio `BrowserView`.
pub fn open_tab(url: String, activate: bool) -> u32 {
    let tab_id = {
        let mut st = state().lock().unwrap();
        let id = st.next_tab_id;
        st.next_tab_id += 1;
        st.tabs.push(Tab {
            id,
            view: None,
            browser: None,
            title: String::new(),
            url: url.clone(),
            loading: url != "about:blank",
            title_btn: None,
            close_btn: None,
            sleeping: false,
            sleep_pending: false,
            sleep_snapshot: None,
            restore_snapshot: None,
            keep_awake: false,
            media_playing: false,
            last_active: Instant::now(),
            history: Vec::new(),
            history_idx: 0,
            favicon: None,
            favicon_url: String::new(),
            favicon_request: 0,
            favicon_applied: 0,
        });
        id
    };
    if !attach_view(tab_id, &url) {
        let mut st = state().lock().unwrap();
        if let Some(pos) = st.tab_index(tab_id) {
            st.tabs.remove(pos);
        }
        drop(st);
        native_ui::refresh_all();
        return tab_id;
    }

    if activate {
        activate_tab(tab_id);
    } else {
        native_ui::refresh_all();
    }
    tab_id
}

/// Cambia de pestaña activa; si estaba dormida (paginada a disco), la despierta.
pub fn activate_tab(id: u32) {
    native_ui::close_suggestions();
    close_find();
    let sleeping = {
        let st = state().lock().unwrap();
        match st.tab_index(id) {
            Some(i) => st.tabs[i].view.is_none(),
            None => return,
        }
    };
    if sleeping {
        wake_tab(id);
        return;
    }

    {
        let mut st = state().lock().unwrap();
        let Some(idx) = st.tab_index(id) else { return };

        // La pestaña que deja de estar activa reinicia su contador de inactividad.
        if let Some(prev) = st.active_id {
            if prev != id {
                if let Some(pi) = st.tab_index(prev) {
                    st.tabs[pi].last_active = Instant::now();
                }
            }
        }
        // Si el usuario cambia a una pestaña con sueño pendiente, se cancela (interacción).
        if st.tabs[idx].sleep_pending {
            st.tabs[idx].sleep_pending = false;
            st.tabs[idx].sleep_snapshot = None;
        }
        for (i, tab) in st.tabs.iter().enumerate() {
            if let Some(view) = &tab.view {
                let v = View::from(view);
                v.set_visible(if i == idx { 1 } else { 0 });
            }
        }
        st.active_id = Some(id);
        st.tabs[idx].sleeping = false;
        st.tabs[idx].last_active = Instant::now();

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

/// Despierta una pestaña dormida leyendo su página de disco y recreando su navegador.
fn wake_tab(id: u32) {
    let (title, url, mut history, hist_idx, restore_snapshot) =
        match config::read_page_with_state(id) {
            Some((t, u, h, i, s)) => (t, u, h, i, s),
            None => {
                let st = state().lock().unwrap();
                match st.tab_index(id) {
                    Some(i) => (
                        st.tabs[i].title.clone(),
                        st.tabs[i].url.clone(),
                        st.tabs[i].history.clone(),
                        st.tabs[i].history_idx,
                        None,
                    ),
                    None => return,
                }
            }
        };
    config::remove_page(id);
    let url = if url.is_empty() {
        "about:blank".to_string()
    } else {
        url
    };
    if history.is_empty() && !url.is_empty() {
        history = vec![url.clone()];
    }
    let history_idx = if history.is_empty() {
        0
    } else {
        hist_idx.min(history.len() - 1)
    };
    {
        let mut st = state().lock().unwrap();
        if let Some(i) = st.tab_index(id) {
            st.tabs[i].sleeping = false;
            st.tabs[i].sleep_pending = false;
            st.tabs[i].sleep_snapshot = None;
            st.tabs[i].restore_snapshot = restore_snapshot;
            st.tabs[i].url = url.clone();
            if !title.trim().is_empty() {
                st.tabs[i].title = title;
            }
            st.tabs[i].history = history;
            st.tabs[i].history_idx = history_idx;
            st.tabs[i].last_active = Instant::now();
        }
    }
    if attach_view(id, &url) {
        activate_tab(id);
    } else {
        native_ui::refresh_all();
    }
}

/// Espera máxima por el snapshot de formularios/scroll antes de dormir igualmente.
const SNAPSHOT_TIMEOUT_MS: u64 = 450;
/// Esperas para medir la bajada de PSS tras cerrar el renderer (se queda la mayor).
const FREED_MEASURE_DELAYS_MS: [u64; 2] = [500, 700];

wrap_task! {
    struct SleepTimeout {
        tab_id: u32,
    }
    impl Task {
        fn execute(&self) {
            finish_pending_sleep(self.tab_id);
        }
    }
}

wrap_task! {
    struct FreedMemory {
        delta_mb: u64,
    }
    impl Task {
        fn execute(&self) {
            let updated = {
                let mut st = state().lock().unwrap();
                st.measuring_freed = false;
                if self.delta_mb > 0 {
                    st.freed_mb = st.freed_mb.saturating_add(self.delta_mb);
                    true
                } else {
                    false
                }
            };
            if updated {
                native_ui::refresh_memory_indicator();
            }
        }
    }
}

/// Duerme una pestaña: primero pide a la página un snapshot de formularios/scroll, escribe
/// la página al archivo único, destruye su renderer y estima la RAM liberada.
pub fn sleep_tab(id: u32) {
    let start = {
        let mut st = state().lock().unwrap();
        let Some(idx) = st.tab_index(id) else { return };
        if st.tabs[idx].view.is_none() || st.tabs[idx].sleeping || st.tabs[idx].sleep_pending {
            return; // ya dormida o esperando snapshot
        }
        st.tabs[idx].sleep_pending = true;
        st.tabs[idx].sleep_snapshot = None;
        true
    };
    if !start {
        return;
    }
    if request_snapshot(id) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(SNAPSHOT_TIMEOUT_MS));
            let mut task = SleepTimeout::new(id);
            post_task(ThreadId::UI, Some(&mut task));
        });
    } else {
        finish_sleep(id);
    }
}

fn request_snapshot(tab_id: u32) -> bool {
    let browser = {
        let st = state().lock().unwrap();
        st.tab_index(tab_id).and_then(|i| {
            st.tabs[i]
                .browser
                .clone()
                .or_else(|| st.tabs[i].view.as_ref().and_then(|v| v.browser()))
        })
    };
    let Some(browser) = browser else { return false };
    let Some(frame) = browser.main_frame() else { return false };
    let code = CefString::from(crate::page_state::snapshot_script());
    let src = CefString::from("jupiter://memory/snapshot.js");
    frame.execute_java_script(Some(&code), Some(&src), 0);
    true
}

/// Recibe por consola el snapshot de una pestaña que se está durmiendo y completa el sueño.
pub fn on_sleep_snapshot(tab_id: u32, snapshot: &str) {
    let Some(clean) = crate::page_state::sanitize_snapshot(snapshot) else {
        return;
    };
    let pending = {
        let mut st = state().lock().unwrap();
        match st.tab_index(tab_id) {
            Some(i) if st.tabs[i].sleep_pending => {
                st.tabs[i].sleep_snapshot = Some(clean);
                true
            }
            _ => false,
        }
    };
    if pending {
        finish_sleep(tab_id);
    }
}

fn finish_pending_sleep(id: u32) {
    let pending = {
        let st = state().lock().unwrap();
        st.tab_index(id)
            .map(|i| st.tabs[i].sleep_pending && st.tabs[i].view.is_some())
            .unwrap_or(false)
    };
    if pending {
        finish_sleep(id);
    }
}

fn finish_sleep(id: u32) {
    let before_footprint = crate::memory::total_footprint_mb();
    let before_avail = crate::memory::available_mb();
    let (view, browser, next, measure) = {
        let mut st = state().lock().unwrap();
        let Some(idx) = st.tab_index(id) else { return };
        if !st.tabs[idx].sleep_pending || st.tabs[idx].view.is_none() {
            return;
        }
        st.tabs[idx].sleep_pending = false;
        let snapshot = st.tabs[idx].sleep_snapshot.take();
        let page = {
            let tab = &st.tabs[idx];
            (
                tab.title.clone(),
                tab.url.clone(),
                tab.history.clone(),
                tab.history_idx,
            )
        };
        let _ = config::write_page_with_state(
            id,
            &page.0,
            &page.1,
            &page.2,
            page.3,
            snapshot.as_deref(),
        );
        st.tabs[idx].sleeping = true;
        st.tabs[idx].loading = false;
        st.tabs[idx].media_playing = false;
        st.sleeps = st.sleeps.saturating_add(1);
        let measure = !st.measuring_freed;
        if measure {
            st.measuring_freed = true;
        }
        let was_active = st.active_id == Some(id);
        let mut next = None;
        if was_active {
            st.active_id = None;
            let n = st.tabs.len();
            for off in 1..n {
                let j = (idx + off) % n;
                if st.tabs[j].id != id && st.tabs[j].view.is_some() {
                    next = Some(st.tabs[j].id);
                    break;
                }
            }
        }
        let tab = &mut st.tabs[idx];
        (tab.view.take(), tab.browser.take(), next, measure)
    };

    if let Some(view) = view {
        let mut v = View::from(&view);
        let window = state().lock().unwrap().window.clone();
        if let Some(window) = window {
            window.remove_child_view(Some(&mut v));
        }
        v.set_visible(0);
        drop(v);
        drop(view);
    }
    if let Some(browser) = browser {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
        drop(browser);
    }

    if measure {
        std::thread::spawn(move || {
            let sample_delta = || {
                if let Some(before) = before_footprint {
                    crate::memory::total_footprint_mb()
                        .map(|after| before.saturating_sub(after))
                        .unwrap_or(0)
                } else if let (Some(a0), Some(a1)) = (before_avail, crate::memory::available_mb()) {
                    a1.saturating_sub(a0)
                } else {
                    0
                }
            };
            let mut best_delta = 0;
            for delay in FREED_MEASURE_DELAYS_MS {
                std::thread::sleep(Duration::from_millis(delay));
                best_delta = best_delta.max(sample_delta());
            }
            let mut task = FreedMemory::new(best_delta);
            post_task(ThreadId::UI, Some(&mut task));
        });
    }

    if let Some(next) = next {
        activate_tab(next);
    } else {
        {
            let st = state().lock().unwrap();
            if st.active_id.is_none() {
                if let Some(window) = &st.window {
                    window.set_title(Some(&CefString::from("Jupiter Rust")));
                }
            }
        }
        native_ui::refresh_all();
    }
}

/// ¿Toca dormir alguna pestaña inactiva? (se ejecuta cada 5 s en el hilo UI).
///
/// 1. Por inactividad (`sleep_after_secs`): nunca duerme la activa, ni las fijadas (`★`),
///    ni las que están reproduciendo audio/vídeo (`♪`).
/// 2. Por presión de memoria (LRU): si la RAM libre del sistema baja de `min_free_mb`,
///    duerme la pestaña elegible menos usada; en el siguiente tick reevalúa si hace falta más.
pub fn sleep_tick() {
    let (enabled, timeout, min_free_mb, sleep_never) = {
        let st = state().lock().unwrap();
        (
            st.config.memory_saver,
            st.config.sleep_after_secs,
            st.config.min_free_mb,
            st.config.sleep_never.clone(),
        )
    };
    if !enabled {
        return;
    }

    if timeout > 0 {
        let candidates: Vec<u32> = {
            let st = state().lock().unwrap();
            st.tabs
                .iter()
                .filter(|t| {
                    t.view.is_some()
                        && !t.keep_awake
                        && !t.media_playing
                        && !t.sleep_pending
                        && st.active_id != Some(t.id)
                        && t.last_active.elapsed().as_secs() >= timeout
                        && !config::url_in_domains(&t.url, &sleep_never)
                })
                .map(|t| t.id)
                .collect()
        };
        for id in candidates {
            sleep_tab(id);
        }
    }

    if min_free_mb > 0 {
        if let Some(available) = crate::memory::available_mb() {
            if crate::memory::under_pressure(available, min_free_mb) {
                let candidates: Vec<(u32, u64)> = {
                    let st = state().lock().unwrap();
                    st.tabs
                        .iter()
                        .filter(|t| {
                            t.view.is_some()
                                && !t.keep_awake
                                && !t.media_playing
                                && !t.sleep_pending
                                && st.active_id != Some(t.id)
                                && !config::url_in_domains(&t.url, &sleep_never)
                        })
                        .map(|t| (t.id, t.last_active.elapsed().as_secs()))
                        .collect()
                };
                if let Some(id) = crate::memory::lru_order(&candidates).first().copied() {
                    sleep_tab(id);
                }
            }
        }
    }
}

/// Marca si una pestaña está reproduciendo audio/vídeo (lo reporta el script inyectado).
pub fn update_tab_media(tab_id: u32, playing: bool) {
    let changed = {
        let mut st = state().lock().unwrap();
        match st.tab_index(tab_id) {
            Some(idx) if st.tabs[idx].media_playing != playing => {
                st.tabs[idx].media_playing = playing;
                true
            }
            _ => false,
        }
    };
    if changed {
        native_ui::refresh_tabs();
    }
}

/// Fija/desfija la pestaña activa para que Memory Saver no la duerma.
pub fn toggle_keep_awake_active() {
    {
        let mut st = state().lock().unwrap();
        if let Some(id) = st.active_id {
            if let Some(i) = st.tab_index(id) {
                st.tabs[i].keep_awake = !st.tabs[i].keep_awake;
            }
        }
    }
    native_ui::refresh_all();
}

/// Duerme manualmente la pestaña activa (paginándola a disco).
pub fn sleep_active() {
    let id = { state().lock().unwrap().active_id };
    if let Some(id) = id {
        sleep_tab(id);
    }
}

/// Cierra una pestaña (y su navegador). No cierra la ventana aunque sea la última.
pub fn close_tab(id: u32) {
    let (view, browser, next_id) = {
        let mut st = state().lock().unwrap();
        let Some(pos) = st.tab_index(id) else {
            return;
        };
        let was_active = st.active_id == Some(id);
        let tab = st.tabs.remove(pos);
        config::remove_page(id);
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
    save_session();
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
        open_tab(crate::state::new_tab_url(), true);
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
    native_ui::close_suggestions();
    let url = crate::state::normalize_input(text);
    if !url.is_empty() {
        navigate_active(&url);
    }
}

/// Navega a la sugerencia elegida del autocompletado y devuelve el foco a la página.
pub fn accept_suggestion(index: usize) {
    let url = {
        let st = state().lock().unwrap();
        st.ui
            .as_ref()
            .and_then(|ui| ui.suggestions.get(index))
            .map(|s| s.url.clone())
    };
    native_ui::close_suggestions();
    if let Some(url) = url {
        navigate_active(&url);
    }
    focus_active_page();
}

/// Atrás/adelante con nuestro propio historial por pestaña (así sobrevive al Memory Saver).
pub fn active_back() {
    let target = {
        let mut st = state().lock().unwrap();
        let Some(id) = st.active_id else { return };
        let Some(i) = st.tab_index(id) else { return };
        let tab = &mut st.tabs[i];
        if tab.view.is_none() || tab.history_idx == 0 {
            None
        } else {
            tab.history_idx -= 1;
            Some(tab.history[tab.history_idx].clone())
        }
    };
    if let Some(url) = target {
        navigate_active(&url);
    } else {
        native_ui::refresh_chrome();
    }
}

pub fn active_forward() {
    let target = {
        let mut st = state().lock().unwrap();
        let Some(id) = st.active_id else { return };
        let Some(i) = st.tab_index(id) else { return };
        let tab = &mut st.tabs[i];
        if tab.view.is_none() || tab.history_idx + 1 >= tab.history.len() {
            None
        } else {
            tab.history_idx += 1;
            Some(tab.history[tab.history_idx].clone())
        }
    };
    if let Some(url) = target {
        navigate_active(&url);
    } else {
        native_ui::refresh_chrome();
    }
}

pub fn active_reload() {
    if let Some(browser) = active_browser() {
        browser.reload();
    }
}

/// Abre una pestaña nueva con la página de nueva pestaña y le da el foco.
pub fn new_tab() {
    open_tab(crate::state::new_tab_url(), true);
}

/// Abre el historial de navegación en una pestaña nueva (Ctrl+H).
pub fn open_history() {
    open_tab(crate::history::page_url(), true);
}

/// Abre la página de marcadores en una pestaña nueva (Ctrl+Mayús+O).
pub fn open_bookmarks() {
    open_tab(crate::bookmarks::page_url(), true);
}

/// Abre la página de ajustes en una pestaña nueva (Ctrl+, o engranaje de la barra).
pub fn open_settings() {
    open_tab(crate::settings::page_url(), true);
}

/// Abre la página interna de Descargas en una pestaña nueva.
pub fn open_downloads() {
    open_tab(crate::downloads::page_url(), true);
}

/// Abre la paleta de comandos (`Ctrl+K`): página interna con pestañas, acciones, marcadores
/// e historial. Si la pestaña activa ya es la paleta, solo le devuelve el foco.
pub fn open_palette() {
    let already = {
        let st = state().lock().unwrap();
        st.active_tab()
            .map(|t| t.title == crate::palette::TITLE)
            .unwrap_or(false)
    };
    if already {
        focus_active_page();
        return;
    }
    open_tab(crate::palette::page_url(), true);
    focus_active_page();
}

wrap_task! {
    struct PaletteTask {
        tab_id: u32,
        action: crate::palette::Action,
    }
    impl Task {
        fn execute(&self) {
            run_palette_action(self.tab_id, self.action.clone());
        }
    }
}

/// Encola una acción de la paleta (desde `RequestHandler::on_before_browse`) en el hilo UI.
pub fn dispatch_palette_action(tab_id: Option<u32>, action: crate::palette::Action) {
    let Some(tab_id) = tab_id else { return };
    let mut task = PaletteTask::new(tab_id, action);
    post_task(ThreadId::UI, Some(&mut task));
}

fn run_palette_action(palette_tab: u32, action: crate::palette::Action) {
    use crate::palette::Action;
    match action {
        Action::ActivateTab(id) => {
            let exists = state().lock().unwrap().tab_index(id).is_some();
            if exists && id != palette_tab {
                let palette_exists = state().lock().unwrap().tab_index(palette_tab).is_some();
                if palette_exists {
                    close_tab(palette_tab);
                }
                activate_tab(id);
            }
        }
        Action::CloseTab => close_palette_tab(palette_tab),
        Action::NewTab => navigate_tab(palette_tab, &crate::state::new_tab_url()),
        Action::History => navigate_tab(palette_tab, &crate::history::page_url()),
        Action::Bookmarks => navigate_tab(palette_tab, &crate::bookmarks::page_url()),
        Action::Settings => navigate_tab(palette_tab, &crate::settings::page_url()),
        Action::Shields => navigate_tab(palette_tab, &crate::shields_page::page_url("")),
        Action::Games => navigate_tab(palette_tab, &crate::games::page_url()),
        Action::Downloads => navigate_tab(palette_tab, &crate::downloads::page_url()),
        Action::ToggleBookmarksBar => {
            toggle_bookmarks_bar();
            close_palette_tab(palette_tab);
        }
        Action::Go(query) => {
            let target = crate::state::normalize_input(&query);
            if !target.is_empty() {
                navigate_tab(palette_tab, &target);
            }
        }
    }
}

/// Cierra la pestaña de la paleta; si era la única, abre una nueva antes para no dejar la
/// ventana vacía.
fn close_palette_tab(tab_id: u32) {
    let (exists, count) = {
        let st = state().lock().unwrap();
        (st.tab_index(tab_id).is_some(), st.tabs.len())
    };
    if !exists {
        return;
    }
    if count <= 1 {
        open_tab(crate::state::new_tab_url(), true);
    }
    close_tab(tab_id);
}

/// Navega una pestaña concreta por su id (la paleta pasa a ser la página elegida).
fn navigate_tab(tab_id: u32, url: &str) {
    let browser = {
        let st = state().lock().unwrap();
        st.tab_index(tab_id).and_then(|i| {
            st.tabs[i]
                .browser
                .clone()
                .or_else(|| st.tabs[i].view.as_ref().and_then(|v| v.browser()))
        })
    };
    if let Some(browser) = browser {
        if let Some(frame) = browser.main_frame() {
            let c = CefString::from(url);
            frame.load_url(Some(&c));
        }
    }
}

/// Abre la página interna de Escudos para el sitio de la pestaña activa.
pub fn open_shields() {
    let site = {
        let st = state().lock().unwrap();
        st.active_tab()
            .map(|tab| crate::shields::site_of(&tab.url))
            .unwrap_or_default()
    };
    open_tab(crate::shields_page::page_url(&site), true);
}

/// Añade o quita de marcadores la pestaña web activa (estrella / Ctrl+D).
pub fn toggle_bookmark_active() {
    let info = {
        let st = state().lock().unwrap();
        st.active_tab().and_then(|tab| {
            let url = tab.url.trim();
            if url.is_empty()
                || crate::state::is_internal_url(url)
                || !(url.starts_with("http://") || url.starts_with("https://"))
            {
                None
            } else {
                Some((url.to_string(), tab.title.clone()))
            }
        })
    };
    if let Some((url, title)) = info {
        crate::bookmarks::toggle(&url, &title);
    }
    native_ui::refresh_all();
}

/// Muestra u oculta la barra de marcadores (Ctrl+Mayús+B) y guarda la preferencia.
pub fn toggle_bookmarks_bar() {
    let cfg = {
        let mut st = state().lock().unwrap();
        st.config.show_bookmarks_bar = !st.config.show_bookmarks_bar;
        st.config.clone()
    };
    let _ = config::save(&cfg);
    native_ui::refresh_bookmarks_bar();
}

/// Ajusta el zoom de la página activa: `Some(paso)` acerca/aleja, `None` restablece al 100 %.
pub fn zoom_active(step: Option<f64>) {
    if let Some(browser) = active_browser() {
        if let Some(host) = browser.host() {
            let level = match step {
                Some(delta) => ((host.zoom_level() + delta).clamp(-3.0, 4.0) * 2.0).round() / 2.0,
                None => 0.0,
            };
            host.set_zoom_level(level);
        }
    }
}

/// Cierra la pestaña activa; si era la última, deja una nueva pestaña vacía.
pub fn close_active_tab() {
    let id = state().lock().unwrap().active_id;
    if let Some(id) = id {
        close_tab(id);
    }
    ensure_tab();
}

/// Pasa a la pestaña siguiente o anterior (despertándola si estaba dormida).
pub fn cycle_tab(forward: bool) {
    let target = {
        let st = state().lock().unwrap();
        if st.tabs.is_empty() {
            None
        } else {
            let current = st.active_id.and_then(|id| st.tab_index(id));
            let len = st.tabs.len();
            let next = match current {
                Some(i) if forward => (i + 1) % len,
                Some(i) => (i + len - 1) % len,
                None if forward => 0,
                None => len - 1,
            };
            Some(st.tabs[next].id)
        }
    };
    if let Some(id) = target {
        activate_tab(id);
    }
}

/// Toma el snapshot de formularios/scroll que debe restaurarse tras cargar la pestaña.
pub fn take_restore_snapshot(tab_id: u32) -> Option<String> {
    let mut st = state().lock().unwrap();
    let i = st.tab_index(tab_id)?;
    st.tabs[i].restore_snapshot.take()
}

/// Id propio para “Inspeccionar elemento” en el menú contextual (rango de usuario de CEF).
pub const INSPECT_ELEMENT_MENU_ID: i32 = 26500;

/// Abre DevTools para un navegador concreto (ventana propia de CEF; `window_info` se ignora
/// en BrowserView). Si `inspect` trae coordenadas, inspecciona el elemento de ese punto.
pub fn show_dev_tools_for(browser: &Browser, inspect: Option<(i32, i32)>) {
    let Some(host) = browser.host() else { return };
    let settings = BrowserSettings::default();
    let point = inspect.map(|(x, y)| Point { x, y });
    let mut client = crate::client::DevToolsClient::new();
    host.show_dev_tools(None, Some(&mut client), Some(&settings), point.as_ref());
}

/// Alterna DevTools de la pestaña activa (F12 / Ctrl+Mayús+I).
pub fn toggle_devtools() {
    let Some(browser) = active_browser() else { return };
    let Some(host) = browser.host() else { return };
    if host.has_dev_tools() != 0 {
        host.close_dev_tools();
    } else {
        show_dev_tools_for(&browser, None);
    }
}

/// Abre (o enfoca) DevTools de la pestaña activa (Ctrl+Mayús+J; la consola está en su pestaña).
pub fn open_devtools() {
    let Some(browser) = active_browser() else { return };
    show_dev_tools_for(&browser, None);
}

/// Devuelve el foco del teclado al contenido de la pestaña activa.
pub fn focus_active_page() {
    native_ui::close_suggestions();
    if let Some(browser) = active_browser() {
        if let Some(host) = browser.host() {
            host.set_focus(1);
        }
    }
}

// ---------------------------------------------------------------------------
// Búsqueda en página (Ctrl+F): usa FindHandler de CEF sobre la pestaña activa
// ---------------------------------------------------------------------------

/// Muestra la barra de búsqueda en página y le da el foco.
pub fn open_find() {
    native_ui::close_suggestions();
    native_ui::show_find_bar();
}

/// Actualiza el texto buscado (se llama al escribir en la barrita de búsqueda).
pub fn find_update(query: &str) {
    let q = query.trim();
    if q.is_empty() {
        if let Some(browser) = active_browser() {
            if let Some(host) = browser.host() {
                host.stop_finding(1);
            }
        }
        {
            let mut st = state().lock().unwrap();
            st.find_count = 0;
            st.find_ordinal = 0;
        }
        native_ui::refresh_find_label();
        return;
    }
    if let Some(browser) = active_browser() {
        if let Some(host) = browser.host() {
            let text = CefString::from(q);
            host.find(Some(&text), 1, 0, 0);
        }
    }
}

/// Busca la siguiente (`forward = true`) o anterior coincidencia del texto actual.
pub fn find_next(forward: bool) {
    let query = native_ui::find_query();
    let q = query.trim();
    if q.is_empty() {
        return;
    }
    if let Some(browser) = active_browser() {
        if let Some(host) = browser.host() {
            let text = CefString::from(q);
            host.find(Some(&text), if forward { 1 } else { 0 }, 0, 1);
        }
    }
}

/// Callback de `FindHandler::on_find_result`.
pub fn on_find_result(tab_id: u32, count: i32, ordinal: i32) {
    {
        let mut st = state().lock().unwrap();
        if st.active_id != Some(tab_id) {
            return;
        }
        st.find_count = count;
        st.find_ordinal = ordinal;
    }
    native_ui::refresh_find_label();
}

/// Cierra la barra de búsqueda en página y limpia el resaltado.
pub fn close_find() {
    if let Some(browser) = active_browser() {
        if let Some(host) = browser.host() {
            host.stop_finding(1);
        }
    }
    {
        let mut st = state().lock().unwrap();
        st.find_count = 0;
        st.find_ordinal = 0;
    }
    native_ui::hide_find_bar();
}

// ---------------------------------------------------------------------------
// Callbacks desde los handlers de CEF
// ---------------------------------------------------------------------------

fn window_title_for(tab: &Tab) -> String {
    let title = tab.title.trim();
    if title.is_empty() || title == "about:blank" || tab.sleeping {
        "Jupiter Rust".to_string()
    } else {
        format!("{title} — Jupiter Rust")
    }
}

pub fn update_tab_title(tab_id: u32, title: String) {
    let tab_url = {
        let mut st = state().lock().unwrap();
        let Some(idx) = st.tab_index(tab_id) else {
            return;
        };
        st.tabs[idx].title = title.clone();
        if st.active_id == Some(tab_id) {
            if let Some(window) = &st.window {
                let full = window_title_for(&st.tabs[idx]);
                window.set_title(Some(&CefString::from(full.as_str())));
            }
        }
        st.tabs[idx].url.clone()
    };
    if !tab_url.is_empty() && !crate::state::is_internal_url(&tab_url) {
        crate::history::update_title(&tab_url, &title);
        crate::bookmarks::update_title(&tab_url, &title);
    }
    native_ui::refresh_tabs();
}

pub fn update_tab_url(tab_id: u32, url: String) {
    if url.is_empty() {
        return;
    }
    if crate::state::is_internal_url(&url) {
        let is_active = {
            let mut st = state().lock().unwrap();
            if let Some(idx) = st.tab_index(tab_id) {
                st.tabs[idx].url.clear();
            }
            st.active_id == Some(tab_id)
        };
        if is_active {
            native_ui::refresh_chrome();
        }
        return;
    }
    let history_url = url.clone();
    let (is_active, changed) = {
        let mut st = state().lock().unwrap();
        if let Some(idx) = st.tab_index(tab_id) {
            let tab = &mut st.tabs[idx];
            let changed = tab.url != url;
            tab.url = url.clone();
            if tab.history.is_empty() {
                tab.history.push(url);
                tab.history_idx = 0;
            } else {
                let cur = tab.history.get(tab.history_idx).cloned();
                if cur.as_deref() != Some(url.as_str()) {
                    if tab.history_idx > 0
                        && tab.history.get(tab.history_idx - 1).map(|s| s.as_str())
                            == Some(url.as_str())
                    {
                        // Navegación hacia atrás (nuestra o del propio navegador).
                        tab.history_idx -= 1;
                    } else if tab.history_idx + 1 < tab.history.len()
                        && tab.history[tab.history_idx + 1] == url
                    {
                        // Navegación hacia adelante.
                        tab.history_idx += 1;
                    } else {
                        // Navegación nueva: descartar el futuro y apilar.
                        tab.history.truncate(tab.history_idx + 1);
                        tab.history.push(url);
                        tab.history_idx = tab.history.len() - 1;
                    }
                }
            }
            (st.active_id == Some(tab_id), changed)
        } else {
            (false, false)
        }
    };
    if changed {
        crate::history::record(&history_url, "");
    }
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
    let mut st = state().lock().unwrap();
    if let Some(id) = browser_id {
        st.browser_to_tab.remove(&id);
    }
    if let Some(idx) = st.tab_index(tab_id) {
        st.tabs[idx].browser = None;
    }
    st.browser_count = st.browser_count.saturating_sub(1);
}
