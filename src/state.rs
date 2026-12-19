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

/// Página de nueva pestaña (HTML autocontenido, sin red): estilo oscuro de Jupiter,
/// buscador y accesos rápidos. Se sirve como data: URL para no necesitar servidor.
/// CSS extra de la página de nueva pestaña (encima de `page_theme::BASE_CSS`).
const NEW_TAB_CSS: &str = r#"
html,body{height:100%;margin:0}
body{background:radial-gradient(900px 520px at 12% -8%,rgba(124,108,255,.22),transparent 62%),radial-gradient(900px 560px at 92% 4%,rgba(159,184,255,.12),transparent 58%),#0b0d12;display:flex;align-items:center;justify-content:center;padding:32px;overflow:hidden;position:relative}
.topbar{position:fixed;top:20px;left:24px;right:24px;display:flex;justify-content:space-between;align-items:center;font-size:12px;color:var(--muted);z-index:2}
.topbar .brand{margin:0;font-size:13px}
.orb.brand-orb{width:22px;height:22px;box-shadow:0 0 18px rgba(232,149,74,.42)}
.pill{padding:5px 11px;border-radius:999px;border:1px solid rgba(124,108,255,.32);background:rgba(124,108,255,.12);color:#c9c2ff;font-size:10px;letter-spacing:.10em;font-weight:700}
.hero{width:min(760px,100%);display:flex;flex-direction:column;align-items:center;text-align:center;position:relative;z-index:1}
.orb.hero-orb{width:94px;height:94px;margin-top:6px;position:relative;box-shadow:0 0 0 1px rgba(255,255,255,.12) inset,0 18px 46px rgba(232,149,74,.30),0 0 58px rgba(124,108,255,.12)}
.orb.hero-orb::after{content:'';position:absolute;inset:-13px -4px;border-radius:50%;border:1px solid rgba(255,255,255,.10);transform:rotate(-18deg) scaleY(.38)}
h1{margin:20px 0 0;font-size:46px;line-height:1;letter-spacing:-.03em;font-weight:800;background:linear-gradient(120deg,#ffffff 15%,#d6d0ff 58%,#9fb8ff 100%);-webkit-background-clip:text;background-clip:text;color:transparent}
.subtitle{margin:10px 0 28px;color:var(--muted);font-size:14px}
.search{width:min(640px,100%);max-width:640px;position:relative}
.search svg{left:18px;width:18px;height:18px}
.search input{height:56px;border-radius:18px;border:1px solid rgba(255,255,255,.10);background:linear-gradient(180deg,rgba(25,29,40,.94),rgba(17,19,27,.94));font-size:15.5px;padding:0 20px 0 50px;box-shadow:0 10px 30px rgba(0,0,0,.24);transition:border-color .15s,box-shadow .15s}
.search input:focus{border-color:rgba(124,108,255,.85);box-shadow:0 0 0 4px rgba(124,108,255,.18),0 10px 30px rgba(0,0,0,.28)}
.cards{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px;width:min(640px,100%);margin-top:22px}
.cards a{display:flex;align-items:center;gap:11px;padding:12px 14px;border-radius:14px;background:rgba(25,29,40,.68);border:1px solid rgba(255,255,255,.07);text-decoration:none;color:#e8ebf5;text-align:left;transition:transform .15s,border-color .15s,background .15s}
.cards a:hover{transform:translateY(-1px);background:rgba(31,36,51,.92);border-color:rgba(124,108,255,.45)}
.tile{width:32px;height:32px;border-radius:10px;display:grid;place-items:center;font-weight:800;font-size:13px;color:#0c0e16;flex:0 0 auto}
.yt .tile{background:linear-gradient(135deg,#ff8a8a,#ff4d4d)}
.wiki .tile{background:linear-gradient(135deg,#f6f7fb,#b9c2d8)}
.gh .tile{background:linear-gradient(135deg,#d9d2ff,#9b8fff)}
.x .tile{background:linear-gradient(135deg,#d7e3ff,#9fb8ff)}
.reddit .tile{background:linear-gradient(135deg,#ffd3a1,#ff9d6c)}
.mdn .tile{background:linear-gradient(135deg,#9ff0d1,#63d5a8)}
.name{display:flex;flex-direction:column;gap:1px;min-width:0}
.name strong{font-size:13px;font-weight:650;color:var(--text-strong)}
.name span{font-size:11px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.footer{position:fixed;bottom:18px;left:0;right:0;display:flex;justify-content:center;gap:16px;flex-wrap:wrap;color:var(--faint);font-size:11px;padding:0 20px}
.footer span{display:inline-flex;align-items:center;gap:5px}
kbd{font:inherit;font-size:10.5px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.08)}
@media(max-width:620px){.cards{grid-template-columns:repeat(2,minmax(0,1fr))}.footer{display:none}}
"#;

fn new_tab_html(search_url: &str) -> String {
    let mut html = String::with_capacity(12_000);
    html.push_str(&crate::page_theme::page_start("Nueva pestaña", NEW_TAB_CSS));
    html.push_str("<body><div class=\"topbar\"><div class=\"brand\"><span class=\"orb brand-orb\"></span>Jupiter</div><span class=\"pill\">RUST · CEF VIEWS</span></div>");
    html.push_str("<main class=\"hero\"><div class=\"orb hero-orb\"></div><h1>Jupiter</h1>");
    html.push_str("<p class=\"subtitle\">Navegador en Rust · rápido y ligero</p>");
    html.push_str("<form class=\"search\" action=\"");
    html.push_str(search_url);
    html.push_str("\" method=\"GET\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str("<input name=\"q\" autofocus autocomplete=\"off\" placeholder=\"Busca en la web o escribe una dirección\"></form>");
    html.push_str("<div class=\"cards\">");
    for (cls, tile, name, host, url) in [
        ("yt", "Y", "YouTube", "youtube.com", "https://www.youtube.com/"),
        ("wiki", "W", "Wikipedia", "es.wikipedia.org", "https://es.wikipedia.org/"),
        ("gh", "G", "GitHub", "github.com", "https://github.com/"),
        ("x", "X", "X", "x.com", "https://x.com/"),
        ("reddit", "R", "Reddit", "reddit.com", "https://www.reddit.com/"),
        ("mdn", "M", "MDN", "developer.mozilla.org", "https://developer.mozilla.org/"),
    ] {
        html.push_str(&format!(
            "<a class=\"{cls}\" href=\"{url}\"><span class=\"tile\">{tile}</span><span class=\"name\"><strong>{name}</strong><span>{host}</span></span></a>"
        ));
    }
    html.push_str("</div></main>");
    html.push_str("<div class=\"footer\"><span><kbd>Ctrl</kbd>+<kbd>L</kbd> dirección</span><span><kbd>Ctrl</kbd>+<kbd>T</kbd> nueva pestaña</span><span><kbd>Ctrl</kbd>+<kbd>F</kbd> buscar</span><span><kbd>Ctrl</kbd>+<kbd>,</kbd> ajustes</span></div>");
    html.push_str("</body></html>");
    html
}

/// URL data: autocontenida para una página interna (sin red ni servidor local).
/// Si el tema de páginas es `black` (ajustes), se inyecta el fondo negro OLED.
pub fn html_data_url(html: &str) -> String {
    let black = STATE
        .get()
        .and_then(|m| m.lock().ok().map(|st| st.config.page_theme == "black"))
        .unwrap_or(false);
    let themed;
    let source = if black && html.contains("</head>") {
        themed = html.replacen(
            "</head>",
            "<style>body{background:#050608 !important}body::before,body::after{display:none !important}</style></head>",
            1,
        );
        themed.as_str()
    } else {
        html
    };
    let mut out = String::with_capacity(source.len() * 2 + 32);
    out.push_str("data:text/html;charset=utf-8,");
    for b in source.bytes() {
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

/// URL data: de la página de nueva pestaña (usa el buscador configurado en Ajustes).
pub fn new_tab_url() -> String {
    let search = STATE
        .get()
        .and_then(|m| m.lock().ok().map(|st| st.config.search_url().to_string()))
        .unwrap_or_else(|| SEARCH_URL.to_string());
    html_data_url(&new_tab_html(&search))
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
    /// Dormida = su vista/navegador se destruyó y su página está en disco.
    pub sleeping: bool,
    /// Hay una petición de snapshot en curso antes de destruir el renderer.
    pub sleep_pending: bool,
    /// Snapshot JSON de formularios/scroll capturado mientras se duerme.
    pub sleep_snapshot: Option<String>,
    /// Snapshot JSON pendiente de aplicar tras despertar y terminar la carga.
    pub restore_snapshot: Option<String>,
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

/// Título provisional de una pestaña restaurada dormida: el dominio, sin `www.`.
pub fn sleeping_title(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else {
        return "Nueva pestaña".to_string();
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
        "Nueva pestaña".to_string()
    } else {
        host.to_string()
    }
}

/// Controles nativos de CEF Views que forman la interfaz (sin React ni renderer propio).
#[allow(dead_code)]
pub struct NativeUi {
    pub tabstrip: Panel,
    pub toolbar: Panel,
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
    pub shields_btn: LabelButton,
    pub plus_btn: LabelButton,
    pub settings_btn: LabelButton,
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
    pub config: Config,
    /// Resultado de la última búsqueda en página (`on_find_result`).
    pub find_count: i32,
    pub find_ordinal: i32,
    /// Pestañas dormidas en esta sesión y RAM estimada liberada (PSS de renderers).
    pub sleeps: u32,
    pub freed_mb: u64,
    pub measuring_freed: bool,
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
            config,
            find_count: 0,
            find_ordinal: 0,
            sleeps: 0,
            freed_mb: 0,
            measuring_freed: false,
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
        let html = new_tab_html(crate::config::SEARCH_DUCKDUCKGO);
        assert!(html.contains("action=\"https://duckduckgo.com/?q=\""));
        assert!(html.contains("RUST · CEF VIEWS"));
        assert!(html.contains("https://github.com/"));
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
        assert_eq!(sleeping_title("about:blank"), "Nueva pestaña");
        assert_eq!(sleeping_title(""), "Nueva pestaña");
    }
}
