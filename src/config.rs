//! Configuración del usuario y "paginación" de pestañas a disco (Memory Saver).
//!
//! Archivo de configuración: `%LOCALAPPDATA%\JupiterRust\config.txt` (clave=valor):
//!   memory_saver=1        activa dormir pestañas inactivas
//!   sleep_after_secs=300  segundos de inactividad antes de dormir (0 = nunca)
//!   min_free_mb=512       si la RAM libre del sistema baja de esto, se duermen inactivas (LRU); 0 = no
//!   show_bookmarks_bar=1  muestra la barra de marcadores (Ctrl+Mayús+B la alterna)
//!   search_engine=google  buscador de la barra: google | duckduckgo | bing
//!   shields_enabled=1     Escudos activados (bloqueo de anuncios/rastreadores)
//!   shields_allowlist=    dominios donde los Escudos están desactivados (separados por coma)
//!   cosmetic_filters=1    filtros cosméticos (ocultar anuncios/huecos con CSS)
//!   scriptlets=1          scriptlets (pequeños JS de bloqueo de anuncios/rastreadores)
//!   cookie_notices=1      ocultar avisos/banners de cookies
//!   accent=violet         acento de la interfaz: violet | blue | emerald | amber | rose
//!   page_theme=aurora     fondo de páginas internas: aurora | black | ocean | sunset
//!   mica=0                fondo Mica de Windows 11 (experimental; 0/1, solo Windows)
//!
//! Sesión entre arranques: `%LOCALAPPDATA%\JupiterRust\session.txt`
//! (índice activo + URLs de las pestañas y si estaban fijadas).
//!
//! Páginas de pestañas dormidas: `%LOCALAPPDATA%\JupiterRust\paging\tab-<id>.page`
//! (gzip: título + URL + historial). Se lee también el formato de texto antiguo.

use std::io::{Read, Write};
use std::path::PathBuf;

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

pub const SEARCH_GOOGLE: &str = "https://www.google.com/search?q=";
pub const SEARCH_DUCKDUCKGO: &str = "https://duckduckgo.com/?q=";
pub const SEARCH_BING: &str = "https://www.bing.com/search?q=";

#[derive(Clone)]
pub struct Config {
    pub memory_saver: bool,
    pub sleep_after_secs: u64,
    pub min_free_mb: u64,
    pub show_bookmarks_bar: bool,
    pub search_engine: String,
    pub shields_enabled: bool,
    pub shields_allowlist: Vec<String>,
    pub cosmetic_filters: bool,
    pub scriptlets: bool,
    pub cookie_notices: bool,
    pub accent: String,
    pub page_theme: String,
    pub mica: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            memory_saver: true,
            sleep_after_secs: 300,
            min_free_mb: 512,
            show_bookmarks_bar: true,
            search_engine: "google".to_string(),
            shields_enabled: true,
            shields_allowlist: Vec::new(),
            cosmetic_filters: true,
            scriptlets: true,
            cookie_notices: true,
            accent: "violet".to_string(),
            page_theme: "aurora".to_string(),
            mica: false,
        }
    }
}

impl Config {
    /// URL base del buscador elegido (con `?q=` al final).
    pub fn search_url(&self) -> &'static str {
        match self.search_engine.as_str() {
            "duckduckgo" => SEARCH_DUCKDUCKGO,
            "bing" => SEARCH_BING,
            _ => SEARCH_GOOGLE,
        }
    }
}

fn parse_bool(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on" | "si" | "sí" | "yes"
    )
}

fn valid_engine(v: &str) -> Option<String> {
    match v.trim().to_ascii_lowercase().as_str() {
        "google" => Some("google".to_string()),
        "duckduckgo" | "ddg" => Some("duckduckgo".to_string()),
        "bing" => Some("bing".to_string()),
        _ => None,
    }
}

/// Normaliza una URL o host a dominio en minúsculas, sin esquema, ruta, puerto ni `www.`.
/// Devuelve `None` si no parece un dominio válido.
pub fn normalize_domain(input: &str) -> Option<String> {
    let mut s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Some((_, rest)) = s.split_once("://") {
        s = rest.to_string();
    }
    let cut = s
        .find(|c| matches!(c, '/' | '?' | '#'))
        .unwrap_or(s.len());
    s.truncate(cut);
    if let Some((host, _port)) = s.split_once(':') {
        s = host.to_string();
    }
    let s = s
        .trim_end_matches('.')
        .trim_start_matches("www.")
        .to_string();
    if s.is_empty()
        || s.contains(char::is_whitespace)
        || !s.chars().any(|c| c.is_ascii_alphanumeric())
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        return None;
    }
    Some(s)
}

fn parse_allowlist(value: &str) -> Vec<String> {
    let mut domains: Vec<String> = value
        .split(',')
        .filter_map(normalize_domain)
        .collect();
    domains.sort();
    domains.dedup();
    domains
}

/// Normaliza el identificador de un fondo de páginas internas.
pub fn normalize_page_theme(v: &str) -> Option<String> {
    match v.trim().to_lowercase().as_str() {
        "aurora" | "default" => Some("aurora".to_string()),
        "black" | "negro" | "oled" => Some("black".to_string()),
        "ocean" | "oceano" | "océano" => Some("ocean".to_string()),
        "sunset" | "atardecer" => Some("sunset".to_string()),
        _ => None,
    }
}

/// Normaliza el identificador de un acento de la interfaz.
pub fn normalize_accent(v: &str) -> Option<String> {
    match v.trim().to_lowercase().as_str() {
        "violet" | "violeta" | "purple" | "morado" => Some("violet".to_string()),
        "blue" | "azul" => Some("blue".to_string()),
        "emerald" | "green" | "verde" | "esmeralda" => Some("emerald".to_string()),
        "amber" | "ambar" | "ámbar" | "orange" | "naranja" => Some("amber".to_string()),
        "rose" | "rosa" | "pink" => Some("rose".to_string()),
        _ => None,
    }
}

/// Parsea el texto de `config.txt` (función pura para pruebas).
pub fn parse_config(text: &str) -> Config {
    let mut cfg = Config::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "memory_saver" => cfg.memory_saver = parse_bool(v),
            "sleep_after_secs" => {
                if let Ok(n) = v.parse::<u64>() {
                    cfg.sleep_after_secs = n;
                }
            }
            "min_free_mb" => {
                if let Ok(n) = v.parse::<u64>() {
                    cfg.min_free_mb = n;
                }
            }
            "show_bookmarks_bar" => cfg.show_bookmarks_bar = parse_bool(v),
            "search_engine" => {
                if let Some(e) = valid_engine(v) {
                    cfg.search_engine = e;
                }
            }
            "shields_enabled" => cfg.shields_enabled = parse_bool(v),
            "shields_allowlist" => cfg.shields_allowlist = parse_allowlist(v),
            "cosmetic_filters" => cfg.cosmetic_filters = parse_bool(v),
            "scriptlets" => cfg.scriptlets = parse_bool(v),
            "cookie_notices" => cfg.cookie_notices = parse_bool(v),
            "accent" => {
                if let Some(a) = normalize_accent(v) {
                    cfg.accent = a;
                }
            }
            "page_theme" => {
                if let Some(t) = normalize_page_theme(v) {
                    cfg.page_theme = t;
                }
            }
            "mica" => cfg.mica = parse_bool(v),
            _ => {}
        }
    }
    cfg
}

/// Serializa la configuración a texto (función pura para pruebas).
pub fn format_config(cfg: &Config) -> String {
    format!(
        "# Jupiter Rust - configuracion\n\
         # memory_saver=1 activa el ahorro de RAM (dormir pestanas inactivas)\n\
         # sleep_after_secs: segundos de inactividad antes de dormir (0 = nunca)\n\
         # min_free_mb: si la RAM libre baja de este umbral se duermen inactivas (LRU; 0 = no)\n\
         # show_bookmarks_bar=1 muestra la barra de marcadores (Ctrl+Mayus+B)\n\
         # search_engine=google|duckduckgo|bing buscador de la barra\n\
         # shields_enabled=1 activa los Escudos\n\
         # shields_allowlist=dominios donde los Escudos estan desactivados (coma)\n\
         # cosmetic_filters=1 filtros cosmeticos (CSS) de las listas\n\
         # scriptlets=1 scriptlets JS de bloqueo\n\
         # cookie_notices=1 ocultar avisos de cookies\n\
         # accent=violet|blue|emerald|amber|rose acento de la interfaz\n\
         # page_theme=aurora|black|ocean|sunset fondo de las paginas internas\n\
         # mica=0 fondo Mica de Windows 11 (experimental, solo Windows)\n\
         memory_saver={}\n\
         sleep_after_secs={}\n\
         min_free_mb={}\n\
         show_bookmarks_bar={}\n\
         search_engine={}\n\
         shields_enabled={}\n\
         shields_allowlist={}\n\
         cosmetic_filters={}\n\
         scriptlets={}\n\
         cookie_notices={}\n\
         accent={}\n\
         page_theme={}\n\
         mica={}\n",
        cfg.memory_saver as u8,
        cfg.sleep_after_secs,
        cfg.min_free_mb,
        cfg.show_bookmarks_bar as u8,
        cfg.search_engine,
        cfg.shields_enabled as u8,
        cfg.shields_allowlist.join(","),
        cfg.cosmetic_filters as u8,
        cfg.scriptlets as u8,
        cfg.cookie_notices as u8,
        cfg.accent,
        cfg.page_theme,
        cfg.mica as u8
    )
}

/// Carpeta de datos de usuario:
///   - Windows: `%LOCALAPPDATA%\JupiterRust`
///   - Linux/Unix: `$XDG_DATA_HOME/JupiterRust` o `~/.local/share/JupiterRust`
///   - Si no hay variables: `%TEMP%` / `/tmp` + `JupiterRust`.
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("LOCALAPPDATA") {
        if !dir.is_empty() {
            return PathBuf::from(dir).join("JupiterRust");
        }
    }
    if !cfg!(target_os = "windows") {
        if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
            if !dir.is_empty() {
                return PathBuf::from(dir).join("JupiterRust");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                return PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("JupiterRust");
            }
        }
    }
    std::env::temp_dir().join("JupiterRust")
}

pub fn paging_dir() -> PathBuf {
    data_dir().join("paging")
}

pub fn load() -> Config {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("config.txt");
    let mut cfg = Config::default();
    if !path.exists() {
        let _ = std::fs::write(&path, format_config(&cfg));
        return cfg;
    }
    if let Ok(text) = std::fs::read_to_string(&path) {
        cfg = parse_config(&text);
    }
    cfg
}

/// Escribe la configuración completa (se llama al alternar opciones desde la UI).
pub fn save(cfg: &Config) -> std::io::Result<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("config.txt"), format_config(cfg))
}

pub fn page_file(tab_id: u32) -> PathBuf {
    paging_dir().join(format!("tab-{tab_id}.page"))
}

fn clean_field(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

/// Texto plano de una página paginada (título, URL, índice y URLs del historial).
fn format_page(title: &str, url: &str, history: &[String], history_idx: usize) -> String {
    let mut text = format!(
        "{}\n{}\n{}\n",
        clean_field(title),
        clean_field(url),
        history_idx
    );
    for h in history {
        text.push_str(&clean_field(h));
        text.push('\n');
    }
    text
}

fn parse_page_text(text: &str) -> (String, String, Vec<String>, usize) {
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("").to_string();
    let url = lines.next().unwrap_or("").to_string();
    let idx_line = lines.next().unwrap_or("");
    let history: Vec<String> = lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.to_string())
        .collect();
    let history_idx = idx_line.parse::<usize>().unwrap_or(0);
    (title, url, history, history_idx)
}

/// Codifica la página de una pestaña dormida con gzip (el renderer se destruye y su
/// estado mínimo queda en disco ocupando menos).
pub fn encode_page(title: &str, url: &str, history: &[String], history_idx: usize) -> Vec<u8> {
    let text = format_page(title, url, history, history_idx);
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    if enc.write_all(text.as_bytes()).is_ok() {
        if let Ok(bytes) = enc.finish() {
            return bytes;
        }
    }
    text.into_bytes()
}

/// Decodifica una página paginada: acepta gzip (cabecera `1f 8b`) o el texto plano antiguo.
pub fn decode_page(bytes: &[u8]) -> Option<(String, String, Vec<String>, usize)> {
    let text = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut dec = GzDecoder::new(bytes);
        let mut out = String::new();
        dec.read_to_string(&mut out).ok()?;
        out
    } else {
        String::from_utf8(bytes.to_vec()).ok()?
    };
    Some(parse_page_text(&text))
}

/// Escribe la página de una pestaña dormida comprimida: título, URL actual, índice del
/// historial y la pila de URLs visitadas (para que atrás/adelante sobrevivan a dormirla).
pub fn write_page(
    tab_id: u32,
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
) -> std::io::Result<()> {
    std::fs::create_dir_all(paging_dir())?;
    let bytes = encode_page(title, url, history, history_idx);
    std::fs::write(page_file(tab_id), bytes)
}

/// Lee la página paginada de una pestaña dormida.
pub fn read_page(tab_id: u32) -> Option<(String, String, Vec<String>, usize)> {
    let bytes = std::fs::read(page_file(tab_id)).ok()?;
    decode_page(&bytes)
}

pub fn remove_page(tab_id: u32) {
    let _ = std::fs::remove_file(page_file(tab_id));
}

// ---------------------------------------------------------------------------
// Sesión (pestañas abiertas entre arranques)
// ---------------------------------------------------------------------------

/// Pestaña guardada en la sesión: URL y si el usuario la había fijado (no dormir).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTab {
    pub url: String,
    pub keep_awake: bool,
}

/// Sesión persistida: índice de la pestaña activa y lista de pestañas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    pub active: usize,
    pub tabs: Vec<SessionTab>,
}

pub fn session_file() -> PathBuf {
    data_dir().join("session.txt")
}

/// Serializa la sesión a texto (función pura para poder probarla).
pub fn format_session(session: &Session) -> String {
    let active = if session.tabs.is_empty() {
        0
    } else {
        session.active.min(session.tabs.len() - 1)
    };
    let mut out = String::from("# Jupiter Rust - sesion\n");
    out.push_str(&format!("active={active}\n"));
    for tab in &session.tabs {
        let clean = tab.url.replace(['\n', '\r', '\t'], "");
        if clean.trim().is_empty() {
            continue;
        }
        let flag = if tab.keep_awake { '1' } else { '0' };
        out.push_str(&format!("tab={flag}\t{clean}\n"));
    }
    out
}

/// Lee la sesión de un texto; devuelve `None` si no hay pestañas válidas.
pub fn parse_session(text: &str) -> Option<Session> {
    let mut session = Session::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix("active=") {
            session.active = value.trim().parse::<usize>().unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("tab=") {
            let Some((flag, url)) = rest.split_once('\t') else {
                continue;
            };
            let url = url.trim();
            if !(url.starts_with("http://")
                || url.starts_with("https://")
                || url.starts_with("file://"))
            {
                continue;
            }
            session.tabs.push(SessionTab {
                url: url.to_string(),
                keep_awake: flag.trim() == "1",
            });
        }
    }
    if session.tabs.is_empty() {
        return None;
    }
    if session.active >= session.tabs.len() {
        session.active = session.tabs.len() - 1;
    }
    Some(session)
}

/// Escribe la sesión en disco.
pub fn write_session(session: &Session) -> std::io::Result<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::write(session_file(), format_session(session))
}

/// Lee la sesión de disco (None si no existe o está vacía/corrupta).
pub fn read_session() -> Option<Session> {
    parse_session(&std::fs::read_to_string(session_file()).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_roundtrip() {
        let original = Session {
            active: 1,
            tabs: vec![
                SessionTab {
                    url: "https://example.com/".to_string(),
                    keep_awake: false,
                },
                SessionTab {
                    url: "https://example.org/ruta?x=1".to_string(),
                    keep_awake: true,
                },
            ],
        };
        let text = format_session(&original);
        assert_eq!(parse_session(&text), Some(original));
    }

    #[test]
    fn active_index_is_clamped() {
        let text = "active=99\ntab=0\thttps://example.com/\ntab=0\thttps://example.org/\n";
        let session = parse_session(text).unwrap();
        assert_eq!(session.active, 1);
    }

    #[test]
    fn invalid_urls_and_empty_sessions_are_discarded() {
        let text = "active=0\ntab=0\tjavascript:alert(1)\ntab=0\tdata:text/html,x\n";
        assert_eq!(parse_session(text), None);
    }

    #[test]
    fn parses_boolean_values() {
        assert!(parse_bool("1"));
        assert!(parse_bool("true"));
        assert!(parse_bool("Sí"));
        assert!(!parse_bool("0"));
        assert!(!parse_bool("off"));
    }

    #[test]
    fn newline_in_url_cannot_break_format() {
        let session = Session {
            active: 0,
            tabs: vec![SessionTab {
                url: "https://example.com/a\nb".to_string(),
                keep_awake: false,
            }],
        };
        let parsed = parse_session(&format_session(&session)).unwrap();
        assert_eq!(parsed.tabs[0].url, "https://example.com/ab");
    }

    #[test]
    fn config_roundtrip_and_validation() {
        let mut cfg = Config::default();
        cfg.memory_saver = false;
        cfg.sleep_after_secs = 120;
        cfg.min_free_mb = 0;
        cfg.show_bookmarks_bar = false;
        cfg.search_engine = "duckduckgo".to_string();
        cfg.shields_enabled = false;
        cfg.shields_allowlist = vec!["ejemplo.com".to_string(), "banco.es".to_string()];
        cfg.cosmetic_filters = false;
        cfg.scriptlets = false;
        cfg.cookie_notices = false;
        cfg.accent = "rose".to_string();
        cfg.page_theme = "sunset".to_string();
        cfg.mica = true;
        let parsed = parse_config(&format_config(&cfg));
        assert!(!parsed.memory_saver);
        assert_eq!(parsed.sleep_after_secs, 120);
        assert_eq!(parsed.min_free_mb, 0);
        assert!(!parsed.show_bookmarks_bar);
        assert_eq!(parsed.search_engine, "duckduckgo");
        assert!(!parsed.shields_enabled);
        assert_eq!(parsed.shields_allowlist, vec!["banco.es", "ejemplo.com"]);
        assert!(!parsed.cosmetic_filters);
        assert!(!parsed.scriptlets);
        assert!(!parsed.cookie_notices);
        assert_eq!(parsed.accent, "rose");
        assert_eq!(parsed.page_theme, "sunset");
        assert!(parsed.mica);
        assert_eq!(parsed.search_url(), SEARCH_DUCKDUCKGO);

        let bad = parse_config("search_engine=yahoo\npage_theme=neon\naccent=neon\nmin_free_mb=x\n");
        let def = Config::default();
        assert_eq!(bad.search_engine, def.search_engine);
        assert_eq!(bad.page_theme, def.page_theme);
        assert_eq!(bad.accent, def.accent);
        assert_eq!(bad.min_free_mb, def.min_free_mb);
        assert_eq!(normalize_page_theme("Océano"), Some("ocean".to_string()));
        assert_eq!(normalize_accent("Ámbar"), Some("amber".to_string()));
        assert_eq!(normalize_accent("blue"), Some("blue".to_string()));

        let allow = parse_config(
            "shields_allowlist=https://www.Ejemplo.com/ruta, mal dominio, ejemplo.com, sub.banco.es\n",
        );
        assert_eq!(allow.shields_allowlist, vec!["ejemplo.com", "sub.banco.es"]);
        assert_eq!(normalize_domain("https://www.YouTube.com:443/watch?v=1"), Some("youtube.com".to_string()));
        assert_eq!(normalize_domain("no válido"), None);
    }

    #[test]
    fn page_is_compressed_and_old_plain_format_still_reads() {
        let urls: Vec<String> = (0..40)
            .map(|i| format!("https://example.com/articulo/{i}?ref=jupiter"))
            .collect();
        let bytes = encode_page("Título", "https://example.com/articulo/39", &urls, 39);
        assert!(bytes.len() < format_page("Título", "https://example.com/articulo/39", &urls, 39).len());
        assert_eq!(&bytes[..2], &[0x1f, 0x8b]);
        let (title, url, history, idx) = decode_page(&bytes).unwrap();
        assert_eq!(title, "Título");
        assert_eq!(url, "https://example.com/articulo/39");
        assert_eq!(history, urls);
        assert_eq!(idx, 39);

        let plain = b"Vieja\nhttps://example.com/\n1\nhttps://example.com/\nhttps://example.org/\n";
        let (t, u, h, i) = decode_page(plain).unwrap();
        assert_eq!(t, "Vieja");
        assert_eq!(u, "https://example.com/");
        assert_eq!(h.len(), 2);
        assert_eq!(i, 1);
    }
}
