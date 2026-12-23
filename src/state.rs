//! Estado compartido del navegador (ventana, pestañas, controles nativos y escudos)
//! y utilidades de URL.

use cef::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use crate::config::Config;
use crate::favicon::FaviconData;
use crate::shields::Shields;

pub const SEARCH_URL: &str = "https://www.google.com/search?q=";

/// Clave de caché de la URL de nueva pestaña: solo depende de lo que pinta el HTML.
fn newtab_cache_key(cfg: &Config, incognito: bool) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        cfg.search_engine,
        cfg.page_theme,
        cfg.accent,
        cfg.weather_enabled as u8,
        cfg.weather_place,
        if incognito { "priv" } else { "normal" }
    )
}

/// URL data: de la página de nueva pestaña / inicio (widgets y buscador configurado).
/// Se cachea por tema/acento/buscador para no regenerar ni percent-codificar el HTML en cada
/// pestaña nueva (se recalcula sola cuando cambia la config).
pub fn new_tab_url() -> String {
    new_tab_url_for(false)
}

/// Igual que `new_tab_url` pero con el aviso visible de modo incógnito si `incognito`.
pub fn new_tab_url_for(incognito: bool) -> String {
    let (key, cfg) = {
        let st = state().lock().unwrap();
        let key = newtab_cache_key(&st.config, incognito);
        if let Some((cached_key, url)) = &st.newtab_url
            && *cached_key == key {
                return url.clone();
            }
        (key, st.config.clone())
    };
    let url = if incognito {
        crate::newtab::page_url_for_mode(&cfg, true)
    } else {
        crate::newtab::page_url_for(&cfg)
    };
    if let Ok(mut st) = state().lock() {
        st.newtab_url = Some((key, url.clone()));
    }
    url
}

/// ¿Es una página interna (`data:text/html`)? No se muestra en la barra de direcciones.
pub fn is_internal_url(url: &str) -> bool {
    url.starts_with("data:text/html")
}

pub static STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();

pub fn state() -> &'static Arc<Mutex<AppState>> {
    STATE.get().expect("estado no inicializado")
}

pub fn set_state(app_state: AppState) {
    let _ = STATE.set(Arc::new(Mutex::new(app_state)));
}

pub struct Tab {
    pub id: u32,
    pub view: Option<BrowserView>,
    pub browser: Option<Browser>,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub title_btn: Option<LabelButton>,
    pub close_btn: Option<LabelButton>,
    /// Estado visual del botón de pestaña para recrearlo solo cuando cambia (activo/acento).
    pub title_active: bool,
    pub title_bg: u32,
    /// Dormida = su vista/navegador se destruyó y su página está en disco.
    pub sleeping: bool,
    /// Hay una petición de snapshot en curso antes de destruir el renderer.
    pub sleep_pending: bool,
    /// Snapshot JSON de formularios/scroll capturado mientras se duerme.
    pub sleep_snapshot: Option<String>,
    /// Snapshot JSON pendiente de aplicar tras despertar y terminar la carga.
    pub restore_snapshot: Option<String>,
    /// Pestaña privada/incógnita: usa el `RequestContext` CEF en memoria (`incognito_ctx`),
    /// no guarda historial, no entra en `session.txt`, no se duerme a disco y no se apila
    /// para Ctrl+Mayús+T.
    pub incognito: bool,
    /// El usuario pidió que esta pestaña no se duerma automáticamente.
    pub keep_awake: bool,
    /// La página está reproduciendo audio o vídeo (script inyectado -> consola); no se duerme.
    pub media_playing: bool,
    pub last_active: Instant,
    /// Historial de navegación (URLs) para atrás/adelante; sobrevive a dormir la pestaña.
    pub history: Vec<String>,
    pub history_idx: usize,
    /// Favicon ya decodificado y clave de la última URL de icono pedida.
    pub favicon: Option<Arc<FaviconData>>,
    pub favicon_url: String,
    /// Nº de petición de favicon en curso (descarta respuestas viejas tras navegar).
    pub favicon_request: u64,
    /// Id del favicon ya pintado en `title_btn` (evita recrear la imagen en cada refresco).
    pub favicon_applied: u64,
}

/// Entrada de la pila de pestañas cerradas para reabrir con Ctrl+Mayús+T.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedTab {
    pub url: String,
    pub keep_awake: bool,
}

/// Máximo de pestañas cerradas que se recuerdan para reabrir.
pub const MAX_CLOSED_TABS: usize = 16;

/// Apila una pestaña cerrada (la más reciente al final) respetando el límite.
pub fn push_closed_tab(stack: &mut Vec<ClosedTab>, tab: ClosedTab) {
    if tab.url.trim().is_empty() || tab.url == "about:blank" {
        return;
    }
    stack.push(tab);
    if stack.len() > MAX_CLOSED_TABS {
        let extra = stack.len() - MAX_CLOSED_TABS;
        stack.drain(0..extra);
    }
}

/// Título provisional de una pestaña restaurada dormida: el dominio, sin `www.`.
pub fn sleeping_title(url: &str) -> String {
    let new_tab = || jupiter_core::i18n::ta("nav.tab_new").to_string();
    let Some((_, rest)) = url.split_once("://") else {
        return new_tab();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let mut host = authority.rsplit('@').next().unwrap_or(authority);
    if host.starts_with('[') {
        if let Some(end) = host.find(']') {
            host = &host[..=end];
        }
    } else if let Some((h, _)) = host.split_once(':') {
        host = h;
    }
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty() || host.len() > 40 {
        new_tab()
    } else {
        host.to_string()
    }
}

/// Controles nativos de CEF Views que forman la interfaz (sin React ni renderer propio).
#[allow(dead_code)]
pub struct NativeUi {
    pub tabstrip: Panel,
    pub toolbar: Panel,
    /// Línea divisoria (1 px) entre pestañas y barra.
    pub divider: Option<Panel>,
    pub bookmarks_bar: Panel,
    pub bookmark_bar_buttons: Vec<LabelButton>,
    pub address: Textfield,
    pub bookmark_btn: LabelButton,
    pub back_btn: LabelButton,
    pub forward_btn: LabelButton,
    pub reload_btn: LabelButton,
    pub keep_btn: LabelButton,
    pub sleep_btn: LabelButton,
    pub memory_btn: LabelButton,
    pub downloads_btn: LabelButton,
    pub shields_btn: LabelButton,
    pub plus_btn: LabelButton,
    pub menu_btn: LabelButton,
    /// Popup nativo de Escudos (overlay bajo el botón Escudos); `None` si está cerrado.
    pub shields_popup: Option<OverlayController>,
    /// Panel desplegable de autocompletado (debajo de la barra de direcciones).
    pub suggest_panel: Panel,
    pub suggest_buttons: Vec<LabelButton>,
    pub suggest_height: Arc<std::sync::atomic::AtomicI32>,
    pub suggestions: Vec<crate::autocomplete::Suggestion>,
    pub suggestion_index: Option<usize>,
    /// Barra de búsqueda en página (Ctrl+F).
    pub find_bar: Panel,
    pub find_input: Textfield,
    pub find_label: LabelButton,
    pub find_prev_btn: LabelButton,
    pub find_next_btn: LabelButton,
    pub find_close_btn: LabelButton,
}

pub struct AppState {
    pub window: Option<Window>,
    pub layout: Option<BoxLayout>,
    pub runtime_style: RuntimeStyle,
    pub tabs: Vec<Tab>,
    pub active_id: Option<u32>,
    pub next_tab_id: u32,
    pub browser_count: usize,
    pub browser_to_tab: HashMap<i32, u32>,
    pub shields: Arc<Shields>,
    pub ui: Option<NativeUi>,
    /// `true` mientras una página (p. ej. vídeo de YouTube) está en pantalla completa HTML:
    /// la UI nativa se oculta y la ventana pasa a pantalla completa.
    pub web_fullscreen: bool,
    pub config: Config,
    /// Resultado de la última búsqueda en página (`on_find_result`).
    pub find_count: i32,
    pub find_ordinal: i32,
    /// Pestañas dormidas en esta sesión y RAM estimada liberada (PSS de renderers).
    pub sleeps: u32,
    pub freed_mb: u64,
    pub measuring_freed: bool,
    /// Caché `(clave, url)` de la página de nueva pestaña según config vigente.
    pub newtab_url: Option<(String, String)>,
    /// Pila de pestañas web cerradas para reabrir con Ctrl+Mayús+T (última al final).
    pub closed_tabs: Vec<ClosedTab>,
    /// `RequestContext` CEF en memoria (sin caché ni cookies en disco) compartido por las
    /// pestañas privadas; se suelta al cerrar la última pestaña incógnito.
    pub incognito_ctx: Option<RequestContext>,
}

impl AppState {
    pub fn new(shields: Arc<Shields>, config: Config) -> Self {
        Self {
            window: None,
            layout: None,
            // ALLOY permite varias BrowserView (una por pestaña) en la misma ventana.
            runtime_style: RuntimeStyle::ALLOY,
            tabs: Vec::new(),
            active_id: None,
            next_tab_id: 1,
            browser_count: 0,
            browser_to_tab: HashMap::new(),
            shields,
            ui: None,
            web_fullscreen: false,
            config,
            find_count: 0,
            find_ordinal: 0,
            sleeps: 0,
            freed_mb: 0,
            measuring_freed: false,
            newtab_url: None,
            closed_tabs: Vec::new(),
            incognito_ctx: None,
        }
    }

    pub fn tab_index(&self, id: u32) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_id
            .and_then(|id| self.tab_index(id))
            .map(|i| &self.tabs[i])
    }
}

/// Convierte lo que escribe el usuario en la barra de direcciones a una URL,
/// usando el buscador configurado (Google por defecto).
pub fn normalize_input(input: &str) -> String {
    let search = STATE
        .get()
        .and_then(|m| m.lock().ok().map(|st| st.config.search_url()))
        .unwrap_or(SEARCH_URL);
    normalize_input_with_search(input, search)
}

/// Igual que `normalize_input` pero con una URL base de búsqueda explícita (pura, testeable).
pub fn normalize_input_with_search(input: &str, search_url: &str) -> String {
    let s = input.trim();
    if s.is_empty() {
        return String::new();
    }

    if let Some(idx) = s.find(':') {
        let scheme = &s[..idx];
        let valid_scheme = !scheme.is_empty()
            && scheme
                .chars()
                .next()
                .map(|c| c.is_ascii_alphabetic())
                .unwrap_or(false)
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
        if valid_scheme {
            let rest = &s[idx + 1..];
            let lower = scheme.to_ascii_lowercase();
            if rest.starts_with("//")
                || matches!(
                    lower.as_str(),
                    "about" | "data" | "file" | "view-source" | "javascript" | "chrome"
                )
            {
                return s.to_string();
            }
        }
    }

    let has_space = s.chars().any(|c| c.is_whitespace());
    if !has_space && looks_like_host(s) {
        if s.starts_with("localhost") || s.starts_with("127.0.0.1") || s.starts_with("[::1]") {
            return format!("http://{s}");
        }
        return format!("https://{s}");
    }

    format!("{}{}", search_url, percent_encode(s))
}

fn looks_like_host(s: &str) -> bool {
    if s.contains('.') && !s.starts_with('.') && !s.ends_with('.') {
        return true;
    }
    s.starts_with("localhost") || s.starts_with("127.0.0.1") || s.starts_with("[::1]")
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_normalization_uses_configured_search_engine() {
        assert_eq!(
            normalize_input_with_search("gato bonito", crate::config::SEARCH_GOOGLE),
            "https://www.google.com/search?q=gato+bonito"
        );
        assert_eq!(
            normalize_input_with_search("gato bonito", crate::config::SEARCH_DUCKDUCKGO),
            "https://duckduckgo.com/?q=gato+bonito"
        );
        assert_eq!(
            normalize_input_with_search("example.com", crate::config::SEARCH_BING),
            "https://example.com"
        );
        assert_eq!(
            normalize_input_with_search("localhost:3000", crate::config::SEARCH_GOOGLE),
            "http://localhost:3000"
        );
        assert_eq!(normalize_input_with_search("  ", crate::config::SEARCH_GOOGLE), "");
    }

    #[test]
    fn new_tab_uses_configured_search_engine() {
        let html = crate::newtab::render_page(&crate::config::Config::default());
        assert!(html.contains("action=\"https://www.google.com/search?q=\""));
        assert!(html.contains("RUST · CEF VIEWS"));
        assert!(html.contains("https://github.com/"));
    }

    #[test]
    fn closed_tab_stack_skips_empty_and_caps_size() {
        let mut stack = Vec::new();
        push_closed_tab(
            &mut stack,
            ClosedTab {
                url: "".to_string(),
                keep_awake: false,
            },
        );
        push_closed_tab(
            &mut stack,
            ClosedTab {
                url: "about:blank".to_string(),
                keep_awake: false,
            },
        );
        assert!(stack.is_empty());
        for i in 0..(MAX_CLOSED_TABS + 3) {
            push_closed_tab(
                &mut stack,
                ClosedTab {
                    url: format!("https://example.com/{i}"),
                    keep_awake: i % 2 == 0,
                },
            );
        }
        assert_eq!(stack.len(), MAX_CLOSED_TABS);
        assert_eq!(stack.first().unwrap().url, "https://example.com/3");
        assert_eq!(
            stack.last().unwrap().url,
            format!("https://example.com/{}", MAX_CLOSED_TABS + 2)
        );
        assert!(stack.last().unwrap().keep_awake);
    }

    #[test]
    fn newtab_cache_key_tracks_render_inputs() {
        let mut cfg = Config::default();
        let base = newtab_cache_key(&cfg, false);
        assert_ne!(newtab_cache_key(&cfg, true), base);
        cfg.page_theme = "ocean".to_string();
        assert_ne!(newtab_cache_key(&cfg, false), base);
        let theme = newtab_cache_key(&cfg, false);
        cfg.accent = "emerald".to_string();
        assert_ne!(newtab_cache_key(&cfg, false), theme);
        let accent = newtab_cache_key(&cfg, false);
        cfg.search_engine = "bing".to_string();
        assert_ne!(newtab_cache_key(&cfg, false), accent);
        let engine = newtab_cache_key(&cfg, false);
        cfg.weather_enabled = true;
        assert_ne!(newtab_cache_key(&cfg, false), engine);
        let weather = newtab_cache_key(&cfg, false);
        cfg.weather_place = "Madrid".to_string();
        assert_ne!(newtab_cache_key(&cfg, false), weather);
        assert_ne!(
            newtab_cache_key(&cfg, true),
            newtab_cache_key(&cfg, false)
        );
    }

    #[test]
    fn sleeping_title_uses_host_of_url() {
        assert_eq!(
            sleeping_title("https://www.example.com/a?b=1"),
            "example.com"
        );
        assert_eq!(
            sleeping_title("http://sub.example.org:8080/x"),
            "sub.example.org"
        );
        assert_eq!(sleeping_title("https://[::1]:8765/"), "[::1]");
        assert_eq!(sleeping_title("https://user@example.net/"), "example.net");
        // El título de pestaña nueva sigue el idioma activo (no depende del locale del runner).
        let new_tab = jupiter_core::i18n::ta("nav.tab_new");
        assert_eq!(sleeping_title("about:blank"), new_tab);
        assert_eq!(sleeping_title(""), new_tab);
    }
}
