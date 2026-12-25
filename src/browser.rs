//! Núcleo del navegador: ventana, pestañas, navegación y Memory Saver (paginación de
//! pestañas inactivas a disco). Todo corre en el hilo UI de CEF salvo el ticker.

use cef::*;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::config;
use crate::native_ui;
use crate::shields::Shields;
use crate::state::{AppState, ClosedTab, Tab, push_closed_tab, state};

/// Se llama una sola vez cuando CEF ya inicializó el contexto (hilo UI).
pub fn init() {
    let cfg = config::load();
    jupiter_core::i18n::set_active(cfg.lang());
    let shields = Arc::new(Shields::new(cfg.shields_enabled));
    shields.set_allowlist(&cfg.shields_allowlist);
    shields.set_page_filters(cfg.cosmetic_filters, cfg.scriptlets, cfg.cookie_notices);
    shields.start_lists_update();
    // Limpiar páginas de una sesión anterior (las pestañas no se restauran entre arranques).
    config::clear_pages();
    crate::state::set_state(AppState::new(shields, cfg));
    start_sleep_ticker();
    crate::single_instance::listen();

    // La ventana y su UI nativa las crea el backend (MainWindowDelegate::on_window_created).
    crate::engine::backend().create_main_window();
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
        // Las pestañas privadas nunca se restauran al arrancar.
        if tab.incognito
            || tab.url.is_empty()
            || tab.url == "about:blank"
            || crate::state::is_internal_url(&tab.url)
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
        title_active: false,
        title_bg: 0,
        sleeping: true,
        sleep_pending: false,
        sleep_snapshot: None,
        restore_snapshot: None,
        incognito: false,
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
    open_tab_with(url, activate, false)
}

/// Crea una pestaña nueva; si `incognito` es `true` usa el contexto privado en memoria de CEF
/// y queda marcada como incógnito (sin historial, sin sesión persistente, sin Memory Saver).
pub fn open_tab_with(url: String, activate: bool, incognito: bool) -> u32 {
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
            title_active: false,
            title_bg: 0,
            sleeping: false,
            sleep_pending: false,
            sleep_snapshot: None,
            restore_snapshot: None,
            incognito,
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
    if !crate::engine::backend().attach_view(tab_id, &url) {
        let mut st = state().lock().unwrap();
        if let Some(pos) = st.tab_index(tab_id) {
            st.tabs.remove(pos);
        }
        if incognito && !st.tabs.iter().any(|t| t.incognito) {
            st.incognito_ctx = None;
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

/// Abre una pestaña privada/incógnita activa con la página de nueva pestaña (con aviso de
/// modo incógnito).
pub fn open_private_tab() -> u32 {
    open_tab_with(crate::state::new_tab_url_for(true), true, true)
}

/// `true` si la pestaña `tab_id` está en modo privado/incógnito.
pub fn tab_is_incognito(tab_id: u32) -> bool {
    let Ok(st) = state().lock() else {
        return false;
    };
    st.tab_index(tab_id)
        .map(|i| st.tabs[i].incognito)
        .unwrap_or(false)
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
        if let Some(prev) = st.active_id
            && prev != id
                && let Some(pi) = st.tab_index(prev) {
                    st.tabs[pi].last_active = Instant::now();
                }
        // Si el usuario cambia a una pestaña con sueño pendiente, se cancela (interacción).
        if st.tabs[idx].sleep_pending {
            st.tabs[idx].sleep_pending = false;
            st.tabs[idx].sleep_snapshot = None;
        }
        st.active_id = Some(id);
        st.tabs[idx].sleeping = false;
        st.tabs[idx].last_active = Instant::now();
    }
    if crate::engine::backend().show_view(id) {
        crate::engine::backend().focus(id);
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
    if crate::engine::backend().attach_view(id, &url) {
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
    let code = crate::page_state::snapshot_script();
    crate::engine::backend().execute_script(tab_id, code, "jupiter://memory/snapshot.js")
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
    let (next, measure) = {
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
        (next, measure)
    };

    // Suelta la vista y cierra el renderer de la pestaña dormida desde el backend.
    crate::engine::backend().detach_view(id);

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
                        && !t.incognito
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

    if min_free_mb > 0
        && let Some(available) = crate::memory::available_mb()
            && crate::memory::under_pressure(available, min_free_mb) {
                let candidates: Vec<(u32, u64)> = {
                    let st = state().lock().unwrap();
                    st.tabs
                        .iter()
                        .filter(|t| {
                            t.view.is_some()
                                && !t.incognito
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
        if let Some(id) = st.active_id
            && let Some(i) = st.tab_index(id) {
                st.tabs[i].keep_awake = !st.tabs[i].keep_awake;
            }
    }
    native_ui::refresh_all();
}

/// Duerme manualmente la pestaña activa (paginándola a disco).
pub fn sleep_active() {
    let id = {
        let st = state().lock().unwrap();
        // Las pestañas privadas nunca se escriben a disco (ni paginadas por Memory Saver).
        match st.active_tab() {
            Some(tab) if !tab.incognito => st.active_id,
            _ => None,
        }
    };
    if let Some(id) = id {
        sleep_tab(id);
    }
}

/// Cierra una pestaña (y su navegador). No cierra la ventana aunque sea la última.
pub fn close_tab(id: u32) {
    let (next_id, was_incognito) = {
        let mut st = state().lock().unwrap();
        let Some(pos) = st.tab_index(id) else {
            return;
        };
        let was_active = st.active_id == Some(id);
        let incognito = st.tabs[pos].incognito;
        if let Some(ui) = st.ui.as_ref() {
            let tab = &st.tabs[pos];
            if let Some(b) = &tab.title_btn {
                let mut v = View::from(b);
                ui.tabstrip.remove_child_view(Some(&mut v));
            }
            if let Some(b) = &tab.close_btn {
                let mut v = View::from(b);
                ui.tabstrip.remove_child_view(Some(&mut v));
            }
        }
        // Recordar la pestaña web cerrada para Ctrl+Mayús+T (las páginas internas no tienen
        // URL propia y no se apilan; las privadas tampoco se reabren en modo normal).
        if !incognito {
            let closed = ClosedTab {
                url: st.tabs[pos].url.clone(),
                keep_awake: st.tabs[pos].keep_awake,
            };
            push_closed_tab(&mut st.closed_tabs, closed);
        }
        let next = if was_active {
            st.active_id = None;
            if pos + 1 < st.tabs.len() {
                Some(st.tabs[pos + 1].id)
            } else if pos > 0 {
                Some(st.tabs[pos - 1].id)
            } else {
                None
            }
        } else {
            None
        };
        // La pestaña sigue en el estado para que el backend suelte su vista/navegador.
        (next, incognito)
    };
    crate::engine::backend().detach_view(id);
    {
        let mut st = state().lock().unwrap();
        if let Some(pos) = st.tab_index(id) {
            st.tabs.remove(pos);
        }
        // Al cerrar la última pestaña privada se suelta el RequestContext en memoria para que
        // la próxima pestaña incógnito empiece con cookies/caché/almacenamiento limpios.
        if was_incognito && !st.tabs.iter().any(|t| t.incognito) {
            st.incognito_ctx = None;
        }
    }
    config::remove_page(id);

    if let Some(next) = next_id {
        activate_tab(next);
    }
    native_ui::refresh_all();
}

/// Reabre la última pestaña web cerrada (Ctrl+Mayús+T). Devuelve `true` si había alguna.
pub fn reopen_closed_tab() -> bool {
    let closed = {
        let mut st = state().lock().unwrap();
        st.closed_tabs.pop()
    };
    let Some(closed) = closed else {
        return false;
    };
    let id = open_tab(closed.url, true);
    if closed.keep_awake {
        let mut st = state().lock().unwrap();
        if let Some(i) = st.tab_index(id) {
            st.tabs[i].keep_awake = true;
        }
    }
    native_ui::refresh_tabs();
    true
}

/// Muestra en la página un aviso discreto cuando un `<video>`/`<audio>` falla porque el motor
/// no decodifica su códec (H.264/AAC/DRM en CEF oficial), con botón para abrir la página en el
/// navegador del sistema. La acción del botón (`jupiter.invalid/open-system`) se intercepta en
/// `client.rs`; no sale a la red ni añade procesos.
pub fn show_media_unsupported_notice(tab_id: u32, page_url: &str) {
    if !(page_url.starts_with("http://") || page_url.starts_with("https://")) {
        return;
    }
    let script = jupiter_core::media_notice::notice_script(jupiter_core::i18n::active());
    crate::engine::backend().execute_script(tab_id, &script, "jupiter://media/unsupported.js");
}

/// Abre la URL de la pestaña activa en el navegador predeterminado del sistema (Edge/Chrome).
/// Es el fallback de compatibilidad para webs que necesitan H.264/AAC o DRM que el CEF oficial
/// no trae (ver `docs/CODECS.md`); no cambia de motor ni de perfil.
pub fn open_active_in_system() {
    let url = {
        state()
            .lock()
            .unwrap()
            .active_tab()
            .map(|tab| tab.url.clone())
            .unwrap_or_default()
    };
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let _ = jupiter_core::downloads::open_with_system(std::path::Path::new(&url));
}

/// Abre el diálogo de impresión de la pestaña activa (menú principal → Imprimir…).
pub fn print_active() {
    let browser = {
        state()
            .lock()
            .unwrap()
            .active_tab()
            .and_then(|tab| tab.browser.clone())
    };
    if let Some(browser) = browser
        && let Some(host) = browser.host() {
            host.print();
        }
}

/// Cierra todos los navegadores (pestañas) al cerrar la ventana.
pub fn close_all_browsers() {
    save_session();
    let count = crate::engine::backend().close_all_views();
    if count == 0 {
        crate::engine::backend().quit();
    }
}

/// Si no quedan pestañas, abre una nueva para no dejar la ventana vacía.
pub fn ensure_tab() {
    let empty = state().lock().unwrap().tabs.is_empty();
    if empty {
        open_tab(crate::state::new_tab_url(), true);
    }
}

fn active_tab_id() -> Option<u32> {
    state().lock().unwrap().active_id
}

pub fn navigate_active(url: &str) {
    if let Some(id) = active_tab_id() {
        crate::engine::backend().navigate(id, url);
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
            Some((id, tab.history[tab.history_idx].clone()))
        }
    };
    if let Some((id, url)) = target {
        crate::engine::backend().navigate(id, &url);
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
            Some((id, tab.history[tab.history_idx].clone()))
        }
    };
    if let Some((id, url)) = target {
        crate::engine::backend().navigate(id, &url);
    } else {
        native_ui::refresh_chrome();
    }
}

pub fn active_reload() {
    if let Some(id) = active_tab_id() {
        crate::engine::backend().reload(id);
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
        Action::NewTab => navigate_tab(
            palette_tab,
            &crate::state::new_tab_url_for(tab_is_incognito(palette_tab)),
        ),
        Action::PrivateTab => {
            open_private_tab();
            close_palette_tab(palette_tab);
        }
        Action::History => navigate_tab(palette_tab, &crate::history::page_url()),
        Action::Bookmarks => navigate_tab(palette_tab, &crate::bookmarks::page_url()),
        Action::Settings => navigate_tab(palette_tab, &crate::settings::page_url()),
        Action::Shields => navigate_tab(palette_tab, &crate::shields_page::page_url("")),
        Action::Games => navigate_tab(palette_tab, &crate::games::page_url()),
        Action::Downloads => navigate_tab(palette_tab, &crate::downloads::page_url()),
        Action::Updates => navigate_tab(palette_tab, &crate::update::page_url()),
        Action::Passwords => navigate_tab(palette_tab, &crate::passwords::page_url()),
        Action::Profiles => navigate_tab(palette_tab, &crate::profiles::page_url()),
        Action::Privacy => navigate_tab(palette_tab, &crate::privacy::page_url()),
        Action::MoveTabLeft => {
            move_active_tab(-1);
        }
        Action::MoveTabRight => {
            move_active_tab(1);
        }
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
    crate::engine::backend().navigate(tab_id, url);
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
    if let Some(id) = active_tab_id() {
        crate::engine::backend().zoom(id, step);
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

/// Mueve la pestaña activa una posición a la izquierda (`delta < 0`) o a la derecha
/// (`delta > 0`) en la barra. Devuelve `true` si cambió de sitio.
pub fn move_active_tab(delta: i32) -> bool {
    if delta == 0 {
        return false;
    }
    let moved = {
        let mut st = state().lock().unwrap();
        let Some(active) = st.active_id else {
            return false;
        };
        let Some(idx) = st.tab_index(active) else {
            return false;
        };
        let target = idx as isize + if delta < 0 { -1 } else { 1 };
        if target < 0 || target >= st.tabs.len() as isize {
            return false;
        }
        let target = target as usize;
        // Las pestañas son valores independientes (handles de vistas incluidos): intercambiarlas
        // en el Vec cambia su orden y conserva ids, estados, historial y foco de la activa.
        st.tabs.swap(idx, target);
        true
    };
    if moved {
        native_ui::refresh_tabs();
        save_session();
    }
    moved
}

/// Toma el snapshot de formularios/scroll que debe restaurarse tras cargar la pestaña.
pub fn take_restore_snapshot(tab_id: u32) -> Option<String> {
    let mut st = state().lock().unwrap();
    let i = st.tab_index(tab_id)?;
    st.tabs[i].restore_snapshot.take()
}

/// Id propio para “Inspeccionar elemento” en el menú contextual (rango de usuario de CEF).
pub const INSPECT_ELEMENT_MENU_ID: i32 = 26500;

/// Id de la pestaña dueña de un `Browser` vivo (consulta `browser_to_tab` y suelta el Mutex).
pub fn tab_id_for_browser(browser: &Browser) -> Option<u32> {
    let browser_id = browser.identifier();
    let st = state().lock().ok()?;
    st.browser_to_tab.get(&browser_id).copied()
}

/// Alterna DevTools de la pestaña activa (F12 / Ctrl+Mayús+I).
pub fn toggle_devtools() {
    if let Some(id) = active_tab_id() {
        crate::engine::backend().toggle_dev_tools(id);
    }
}

/// Abre (o enfoca) DevTools de la pestaña activa (Ctrl+Mayús+J; la consola está en su pestaña).
pub fn open_devtools() {
    if let Some(id) = active_tab_id() {
        crate::engine::backend().show_dev_tools(id, None);
    }
}

/// Devuelve el foco del teclado al contenido de la pestaña activa.
pub fn focus_active_page() {
    native_ui::close_suggestions();
    if let Some(id) = active_tab_id() {
        crate::engine::backend().focus(id);
    }
}

/// Trae la ventana principal al frente (p. ej. al recibir una URL de otra instancia).
pub fn focus_window() {
    let window = state().lock().ok().and_then(|st| st.window.clone());
    if let Some(window) = window {
        window.show();
        window.activate();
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
        if let Some(id) = active_tab_id() {
            crate::engine::backend().stop_find(id);
        }
        {
            let mut st = state().lock().unwrap();
            st.find_count = 0;
            st.find_ordinal = 0;
        }
        native_ui::refresh_find_label();
        return;
    }
    if let Some(id) = active_tab_id() {
        crate::engine::backend().find(id, q, true, false);
    }
}

/// Busca la siguiente (`forward = true`) o anterior coincidencia del texto actual.
pub fn find_next(forward: bool) {
    let query = native_ui::find_query();
    let q = query.trim();
    if q.is_empty() {
        return;
    }
    if let Some(id) = active_tab_id() {
        crate::engine::backend().find(id, q, forward, true);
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
    if let Some(id) = active_tab_id() {
        crate::engine::backend().stop_find(id);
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

pub fn update_tab_title(tab_id: u32, title: String) {
    let (tab_url, incognito) = {
        let mut st = state().lock().unwrap();
        let Some(idx) = st.tab_index(tab_id) else {
            return;
        };
        st.tabs[idx].title = title.clone();
        (st.tabs[idx].url.clone(), st.tabs[idx].incognito)
    };
    if !incognito && !tab_url.is_empty() && !crate::state::is_internal_url(&tab_url) {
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
    let (is_active, changed, incognito) = {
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
            let incognito = tab.incognito;
            (st.active_id == Some(tab_id), changed, incognito)
        } else {
            (false, false, false)
        }
    };
    if changed && !incognito {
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
        if (st.tabs[idx].url.is_empty() || st.tabs[idx].url == "about:blank")
            && let Some(frame) = browser.main_frame() {
                let url = CefString::from(&frame.url()).to_string();
                if !url.is_empty() {
                    st.tabs[idx].url = url;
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
