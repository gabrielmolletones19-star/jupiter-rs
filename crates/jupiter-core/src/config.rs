//! Configuración del usuario y "paginación" de pestañas a disco (Memory Saver).
//!
//! Modo portable: si existe `portable.txt` junto al ejecutable, todos los datos (configuración,
//! sesión, paginación, historial, marcadores, perfil CEF…) van a `<carpeta del exe>/data`.
//!
//! Tema personalizado opcional: `theme.conf` en la misma carpeta, con líneas `clave=valor`
//! (`accent`, `accent_2`, `accent_text`, `bg` en `#RRGGBB`); sobrescribe los colores elegidos
//! en `config.txt` (o del preset activo) para las páginas internas y la barra nativa.
//!
//! Archivo de configuración: `%LOCALAPPDATA%\JupiterRust\config.txt` (clave=valor):
//!   memory_saver=1        activa dormir pestañas inactivas
//!   sleep_after_secs=300  segundos de inactividad antes de dormir (0 = nunca)
//!   min_free_mb=512       si la RAM libre del sistema baja de esto, se duermen inactivas (LRU); 0 = no
//!   sleep_never=          dominios (coma) que nunca se duermen automáticamente (incluye subdominios)
//!   show_bookmarks_bar=1  muestra la barra de marcadores (Ctrl+Mayús+B la alterna)
//!   status_buttons=auto   botones Memory Saver y Descargas: auto | always | never
//!   search_engine=google  buscador de la barra: google | duckduckgo | bing
//!   shields_enabled=1     Escudos activados (bloqueo de anuncios/rastreadores)
//!   shields_allowlist=    dominios donde los Escudos están desactivados (separados por coma)
//!   cosmetic_filters=1    filtros cosméticos (ocultar anuncios/huecos con CSS)
//!   scriptlets=1          scriptlets (pequeños JS de bloqueo de anuncios/rastreadores)
//!   cookie_notices=1      ocultar avisos/banners de cookies
//!   accent=rust           acento de la interfaz: rust | violet | blue | emerald | amber | rose
//!   page_theme=tierra     fondo de páginas internas: tierra | aurora | black | ocean | sunset
//!   theme_preset=         preset de tema embebido (vacío = ninguno; ver Ajustes)
//!   mica=0                fondo Mica de Windows 11 (experimental; 0/1, solo Windows)
//!   weather_enabled=0     widget de clima en el inicio (opt-in; consulta Open-Meteo)
//!   weather_place=        ciudad del widget de clima (p. ej. Madrid; máx. 64 caracteres)
//!
//! Sesión entre arranques: `%LOCALAPPDATA%\JupiterRust\session.txt`
//! (índice activo + URLs de las pestañas y si estaban fijadas).
//!
//! Páginas de pestañas dormidas: `%LOCALAPPDATA%\JupiterRust\paging.bin` (archivo único gzip con
//! un registro por pestaña: título, URL, índice del historial, URLs y snapshot opcional de
//! formularios/scroll). Se siguen leyendo los archivos antiguos `paging/tab-<id>.page`
//! (gzip o texto plano).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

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
    pub sleep_never: Vec<String>,
    pub show_bookmarks_bar: bool,
    /// Visibilidad de los botones Memory Saver y Descargas en la barra:
    /// `auto` (solo si hay actividad), `always` (siempre) o `never` (ocultos).
    pub status_buttons: String,
    pub search_engine: String,
    pub shields_enabled: bool,
    pub shields_allowlist: Vec<String>,
    pub cosmetic_filters: bool,
    pub scriptlets: bool,
    pub cookie_notices: bool,
    pub accent: String,
    pub page_theme: String,
    /// Id de un preset de tema embebido (`""` = ninguno; ver `page_theme::presets`).
    pub theme_preset: String,
    pub mica: bool,
    pub weather_enabled: bool,
    pub weather_place: String,
    /// Solo HTTPS (opt-in): reescribe las navegaciones `http://` de hosts públicos a `https://`.
    pub https_only: bool,
    /// Idioma de la interfaz: `auto` (detecta el locale del sistema) o código soportado
    /// (`es`, `en`, `ru`…; ver `i18n::LANGUAGES`).
    pub language: String,
    /// Sobrescritura de colores cargada de `theme.conf` (no se serialize en `config.txt`).
    pub theme_override: crate::page_theme::ThemeOverride,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            memory_saver: true,
            sleep_after_secs: 300,
            min_free_mb: 512,
            sleep_never: Vec::new(),
            show_bookmarks_bar: true,
            status_buttons: "auto".to_string(),
            search_engine: "google".to_string(),
            shields_enabled: true,
            shields_allowlist: Vec::new(),
            cosmetic_filters: true,
            scriptlets: true,
            cookie_notices: true,
            accent: "rust".to_string(),
            page_theme: "tierra".to_string(),
            theme_preset: String::new(),
            mica: false,
            weather_enabled: false,
            weather_place: String::new(),
            https_only: false,
            language: "es".to_string(),
            theme_override: crate::page_theme::ThemeOverride::default(),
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

    /// Idioma efectivo de la interfaz a partir de `language` y el locale del sistema.
    pub fn lang(&self) -> crate::i18n::Lang {
        crate::i18n::resolve(&self.language, &crate::i18n::system_locale())
    }
}

fn parse_bool(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on" | "si" | "sí" | "yes"
    )
}

/// Normaliza la ciudad del clima: quita caracteres de control, colapsa espacios y limita a 64.
pub fn clean_place(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_space = false;
    for ch in input.chars() {
        if ch.is_control() || ch.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(ch);
    }
    let limited: String = out.chars().take(64).collect();
    limited.trim().to_string()
}

/// Normaliza el identificador del buscador (`google`, `duckduckgo`/`ddg`, `bing`).
pub fn normalize_search_engine(v: &str) -> Option<String> {
    match v.trim().to_ascii_lowercase().as_str() {
        "google" => Some("google".to_string()),
        "duckduckgo" | "ddg" => Some("duckduckgo".to_string()),
        "bing" => Some("bing".to_string()),
        _ => None,
    }
}

fn valid_engine(v: &str) -> Option<String> {
    normalize_search_engine(v)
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
        .find(['/', '?', '#'])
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

/// ¿La URL pertenece a un dominio de la lista (o a uno de sus subdominios)?
pub fn url_in_domains(url: &str, domains: &[String]) -> bool {
    let Some(domain) = normalize_domain(url) else {
        return false;
    };
    domains
        .iter()
        .any(|entry| domain == *entry || domain.ends_with(&format!(".{entry}")))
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
        "tierra" | "earth" => Some("tierra".to_string()),
        "aurora" => Some("aurora".to_string()),
        "default" => Some(crate::page_theme::DEFAULT_BG.to_string()),
        "black" | "negro" | "oled" => Some("black".to_string()),
        "ocean" | "oceano" | "océano" => Some("ocean".to_string()),
        "sunset" | "atardecer" => Some("sunset".to_string()),
        _ => None,
    }
}

/// Normaliza el id de un preset de tema embebido.
/// Vacío/`none`/`ninguno`/`ninguna` → `Some("")` (sin preset); id conocido → `Some(id)`;
/// desconocido → `None` (se ignora al parsear `config.txt` y no cambia nada en Ajustes).
pub fn normalize_theme_preset(v: &str) -> Option<String> {
    crate::page_theme::normalize_preset_id(v)
}

/// Normaliza la visibilidad de los botones Memory Saver y Descargas (`auto|always|never`).
pub fn normalize_status_buttons(v: &str) -> Option<String> {
    match v.trim().to_lowercase().as_str() {
        "auto" | "automatico" | "automático" => Some("auto".to_string()),
        "always" | "siempre" | "show" | "mostrar" => Some("always".to_string()),
        "never" | "nunca" | "hidden" | "hide" | "ocultar" => Some("never".to_string()),
        _ => None,
    }
}

/// Normaliza el identificador de un acento de la interfaz.
pub fn normalize_accent(v: &str) -> Option<String> {
    match v.trim().to_lowercase().as_str() {
        "rust" | "oxido" | "óxido" | "terracota" => Some("rust".to_string()),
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
            "sleep_never" => cfg.sleep_never = parse_allowlist(v),
            "show_bookmarks_bar" => cfg.show_bookmarks_bar = parse_bool(v),
            "status_buttons" => {
                if let Some(s) = normalize_status_buttons(v) {
                    cfg.status_buttons = s;
                }
            }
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
            "theme_preset" => {
                if let Some(p) = normalize_theme_preset(v) {
                    cfg.theme_preset = p;
                }
            }
            "mica" => cfg.mica = parse_bool(v),
            "weather_enabled" => cfg.weather_enabled = parse_bool(v),
            "weather_place" => cfg.weather_place = clean_place(v),
            "https_only" => cfg.https_only = parse_bool(v),
            "language" => {
                if let Some(lang) = crate::i18n::normalize_preference(v) {
                    cfg.language = lang;
                }
            }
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
         # sleep_never=dominio1.com,dominio2.com sitios que nunca se duermen automaticamente\n\
         # show_bookmarks_bar=1 muestra la barra de marcadores (Ctrl+Mayus+B)\n\
         # status_buttons=auto|always|never botones Memory Saver y Descargas (auto = solo con actividad)\n\
         # search_engine=google|duckduckgo|bing buscador de la barra\n\
         # shields_enabled=1 activa los Escudos\n\
         # shields_allowlist=dominios donde los Escudos estan desactivados (coma)\n\
         # cosmetic_filters=1 filtros cosmeticos (CSS) de las listas\n\
         # scriptlets=1 scriptlets JS de bloqueo\n\
         # cookie_notices=1 ocultar avisos de cookies\n\
         # accent=rust|violet|blue|emerald|amber|rose acento de la interfaz\n\
         # page_theme=tierra|aurora|black|ocean|sunset fondo de las paginas internas\n\
         # theme_preset= preset de tema embebido (vacio = ninguno; ver Ajustes)\n\
         # mica=0 fondo Mica de Windows 11 (experimental, solo Windows)\n\
         # weather_enabled=0/1 widget de clima en el inicio (opt-in, consulta Open-Meteo)\n\
         # weather_place=ciudad del clima (p. ej. Madrid; max. 64 caracteres)\n\
         # https_only=0/1 solo HTTPS: reescribe http:// publico a https:// (opt-in)\n\
         # language=auto|es|en|ru idioma de la interfaz (auto detecta el sistema)\n\
         memory_saver={}\n\
         sleep_after_secs={}\n\
         min_free_mb={}\n\
         sleep_never={}\n\
         show_bookmarks_bar={}\n\
         status_buttons={}\n\
         search_engine={}\n\
         shields_enabled={}\n\
         shields_allowlist={}\n\
         cosmetic_filters={}\n\
         scriptlets={}\n\
         cookie_notices={}\n\
         accent={}\n\
         page_theme={}\n\
         theme_preset={}\n\
         mica={}\n\
         weather_enabled={}\n\
         weather_place={}\n\
         https_only={}\n\
         language={}\n",
        cfg.memory_saver as u8,
        cfg.sleep_after_secs,
        cfg.min_free_mb,
        cfg.sleep_never.join(","),
        cfg.show_bookmarks_bar as u8,
        cfg.status_buttons,
        cfg.search_engine,
        cfg.shields_enabled as u8,
        cfg.shields_allowlist.join(","),
        cfg.cosmetic_filters as u8,
        cfg.scriptlets as u8,
        cfg.cookie_notices as u8,
        cfg.accent,
        cfg.page_theme,
        cfg.theme_preset,
        cfg.mica as u8,
        cfg.weather_enabled as u8,
        cfg.weather_place,
        cfg.https_only as u8,
        cfg.language
    )
}

/// Si `https_only` está activo y `url` es `http://` de un host público (no `localhost`,
/// `*.localhost`, `*.local`, loopback, IP privada/enlace local ni `0.0.0.0`), devuelve la
/// misma URL cambiando el esquema a `https://`.
pub fn https_upgrade_url(url: &str, enabled: bool) -> Option<String> {
    if !enabled {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(stripped) = hostport.strip_prefix('[') {
        stripped.split(']').next().unwrap_or("")
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    let host_l = host.to_ascii_lowercase();
    if host_l.is_empty()
        || host_l == "localhost"
        || host_l.ends_with(".localhost")
        || host_l.ends_with(".local")
        || host_l == "::1"
    {
        return None;
    }
    if let Ok(ip) = host_l.parse::<std::net::Ipv4Addr>()
        && (ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()) {
            return None;
        }
    Some(format!("https://{rest}"))
}

/// Archivo marcador que activa el modo portable junto al ejecutable.
pub const PORTABLE_MARKER: &str = "portable.txt";

static BASE_DIR: OnceLock<PathBuf> = OnceLock::new();
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Resuelve la carpeta de datos sin leer el entorno (pura, testeable).
fn resolve_data_dir(
    portable: bool,
    exe_dir: Option<&Path>,
    local_appdata: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
    temp: &Path,
    unix_fallback: bool,
) -> PathBuf {
    if portable
        && let Some(dir) = exe_dir {
            return dir.join("data");
        }
    if let Some(dir) = local_appdata.filter(|d| !d.is_empty()) {
        return PathBuf::from(dir).join("JupiterRust");
    }
    if unix_fallback {
        if let Some(dir) = xdg_data_home.filter(|d| !d.is_empty()) {
            return PathBuf::from(dir).join("JupiterRust");
        }
        if let Some(dir) = home.filter(|d| !d.is_empty()) {
            return PathBuf::from(dir)
                .join(".local")
                .join("share")
                .join("JupiterRust");
        }
    }
    temp.join("JupiterRust")
}

/// Carpeta de datos base (se resuelve una sola vez por proceso), donde viven el perfil
/// «Principal» y `profiles.txt`:
///   - Modo portable (`portable.txt` junto al ejecutable): `<carpeta del exe>/data`.
///   - Windows: `%LOCALAPPDATA%\JupiterRust`
///   - Linux/Unix: `$XDG_DATA_HOME/JupiterRust` o `~/.local/share/JupiterRust`
///   - Si no hay variables: `%TEMP%` / `/tmp` + `JupiterRust`.
pub fn base_data_dir() -> PathBuf {
    BASE_DIR
        .get_or_init(|| {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf));
            let portable = exe_dir
                .as_ref()
                .map(|d| d.join(PORTABLE_MARKER).is_file())
                .unwrap_or(false);
            let local = std::env::var("LOCALAPPDATA").ok();
            let xdg = std::env::var("XDG_DATA_HOME").ok();
            let home = std::env::var("HOME").ok();
            resolve_data_dir(
                portable,
                exe_dir.as_deref(),
                local.as_deref(),
                xdg.as_deref(),
                home.as_deref(),
                &std::env::temp_dir(),
                !cfg!(target_os = "windows"),
            )
        })
        .clone()
}

/// Carpeta de datos del perfil activo (se resuelve una sola vez por proceso): la carpeta base
/// para el perfil «Principal» o `<base>/profiles/<id>` para el resto (ver `profiles.rs`).
pub fn data_dir() -> PathBuf {
    DATA_DIR
        .get_or_init(|| {
            let base = base_data_dir();
            let set = crate::profiles::load_from(&base);
            crate::profiles::data_dir_for(&base, &set)
        })
        .clone()
}

pub fn paging_dir() -> PathBuf {
    data_dir().join("paging")
}

/// Archivo único de paginación (gzip con registros por pestaña).
pub fn paging_archive_file() -> PathBuf {
    data_dir().join("paging.bin")
}

/// Borra la paginación de una sesión anterior (archivo nuevo y carpeta antigua).
pub fn clear_pages() {
    let _ = std::fs::remove_file(paging_archive_file());
    let _ = std::fs::remove_dir_all(paging_dir());
}

pub fn load() -> Config {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("config.txt");
    let mut cfg = Config::default();
    if !path.exists() {
        let _ = std::fs::write(&path, format_config(&cfg));
    } else if let Ok(text) = std::fs::read_to_string(&path) {
        cfg = parse_config(&text);
    }
    if let Ok(theme) = std::fs::read_to_string(dir.join("theme.conf")) {
        cfg.theme_override = crate::page_theme::parse_theme_override(&theme);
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

const SNAPSHOT_LINE_PREFIX: &str = "#snapshot:";
const ARCHIVE_MAGIC: &[u8; 4] = b"JPG1";

fn paging_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

/// Texto plano de una página paginada (título, URL, índice, URLs del historial y snapshot
/// opcional de formularios/scroll en una última línea `#snapshot:<json>`).
fn format_page_with_state(
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
    snapshot: Option<&str>,
) -> String {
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
    if let Some(snap) = snapshot {
        let clean = clean_field(snap);
        if !clean.trim().is_empty() {
            text.push_str(SNAPSHOT_LINE_PREFIX);
            text.push_str(clean.trim());
            text.push('\n');
        }
    }
    text
}

#[cfg(test)]
fn format_page(title: &str, url: &str, history: &[String], history_idx: usize) -> String {
    format_page_with_state(title, url, history, history_idx, None)
}

fn parse_page_with_state(
    text: &str,
) -> (String, String, Vec<String>, usize, Option<String>) {
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("").to_string();
    let url = lines.next().unwrap_or("").to_string();
    let idx_line = lines.next().unwrap_or("");
    let mut history = Vec::new();
    let mut snapshot = None;
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix(SNAPSHOT_LINE_PREFIX) {
            let trimmed = rest.trim();
            if !trimmed.is_empty() {
                snapshot = Some(trimmed.to_string());
            }
            continue;
        }
        history.push(line.to_string());
    }
    let history_idx = idx_line.parse::<usize>().unwrap_or(0);
    (title, url, history, history_idx, snapshot)
}

/// Codifica una página (sin snapshot) con gzip.
#[cfg(test)]
pub fn encode_page(title: &str, url: &str, history: &[String], history_idx: usize) -> Vec<u8> {
    encode_page_with_state(title, url, history, history_idx, None)
}

/// Codifica página + snapshot opcional con gzip (compatibilidad y pruebas).
#[cfg(test)]
pub fn encode_page_with_state(
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
    snapshot: Option<&str>,
) -> Vec<u8> {
    let text = format_page_with_state(title, url, history, history_idx, snapshot);
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    if enc.write_all(text.as_bytes()).is_ok()
        && let Ok(bytes) = enc.finish() {
            return bytes;
        }
    text.into_bytes()
}

/// Decodifica una página paginada (sin snapshot): gzip o texto plano antiguo.
#[cfg(test)]
pub fn decode_page(bytes: &[u8]) -> Option<(String, String, Vec<String>, usize)> {
    let (title, url, history, history_idx, _) = decode_page_with_state(bytes)?;
    Some((title, url, history, history_idx))
}

/// Página descifrada/decodificada junto a su snapshot de formularios/scroll.
pub type PageWithState = (String, String, Vec<String>, usize, Option<String>);

/// Decodifica página + snapshot: acepta gzip (`1f 8b`) o texto plano antiguo.
pub fn decode_page_with_state(bytes: &[u8]) -> Option<PageWithState> {
    let text = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut dec = GzDecoder::new(bytes);
        let mut out = String::new();
        dec.read_to_string(&mut out).ok()?;
        out
    } else {
        String::from_utf8(bytes.to_vec()).ok()?
    };
    Some(parse_page_with_state(&text))
}

/// Serializa el mapa de páginas a un único archivo gzip con cabecera `JPG1`.
fn encode_archive(entries: &HashMap<u32, Vec<u8>>) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(ARCHIVE_MAGIC);
    let mut ids: Vec<u32> = entries.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let data = &entries[&id];
        if data.len() > u32::MAX as usize {
            continue;
        }
        payload.extend_from_slice(&id.to_le_bytes());
        payload.extend_from_slice(&(data.len() as u32).to_le_bytes());
        payload.extend_from_slice(data);
    }
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    if enc.write_all(&payload).is_ok()
        && let Ok(bytes) = enc.finish() {
            return bytes;
        }
    payload
}

/// Decodifica un archivo de paginación (gzip + registros); vacío si está corrupto.
fn decode_archive(bytes: &[u8]) -> HashMap<u32, Vec<u8>> {
    let payload = if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut dec = GzDecoder::new(bytes);
        let mut out = Vec::new();
        if dec.read_to_end(&mut out).is_err() {
            return HashMap::new();
        }
        out
    } else {
        bytes.to_vec()
    };
    if payload.len() < 4 || &payload[..4] != ARCHIVE_MAGIC {
        return HashMap::new();
    }
    let mut entries = HashMap::new();
    let mut pos = 4;
    while pos + 8 <= payload.len() {
        let id = u32::from_le_bytes(payload[pos..pos + 4].try_into().unwrap());
        let len = u32::from_le_bytes(payload[pos + 4..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        if pos + len > payload.len() {
            break;
        }
        entries.insert(id, payload[pos..pos + len].to_vec());
        pos += len;
    }
    entries
}

fn read_archive_map() -> HashMap<u32, Vec<u8>> {
    let Ok(bytes) = std::fs::read(paging_archive_file()) else {
        return HashMap::new();
    };
    decode_archive(&bytes)
}

fn write_archive_map(entries: &HashMap<u32, Vec<u8>>) -> std::io::Result<()> {
    if entries.is_empty() {
        let _ = std::fs::remove_file(paging_archive_file());
        return Ok(());
    }
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::write(paging_archive_file(), encode_archive(entries))
}

/// Escribe la página de una pestaña dormida en el archivo único (sin snapshot).
#[allow(dead_code)]
pub fn write_page(
    tab_id: u32,
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
) -> std::io::Result<()> {
    write_page_with_state(tab_id, title, url, history, history_idx, None)
}

/// Escribe página + snapshot opcional de formularios/scroll en `paging.bin`.
pub fn write_page_with_state(
    tab_id: u32,
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
    snapshot: Option<&str>,
) -> std::io::Result<()> {
    let text = format_page_with_state(title, url, history, history_idx, snapshot);
    let _guard = paging_lock().lock().ok();
    let mut entries = read_archive_map();
    entries.insert(tab_id, text.into_bytes());
    write_archive_map(&entries)
}

/// Lee la página paginada (sin snapshot) del archivo único o del formato antiguo.
#[allow(dead_code)]
pub fn read_page(tab_id: u32) -> Option<(String, String, Vec<String>, usize)> {
    let (title, url, history, history_idx, _) = read_page_with_state(tab_id)?;
    Some((title, url, history, history_idx))
}

/// Lee página + snapshot del archivo único; si no está, prueba `paging/tab-<id>.page`.
pub fn read_page_with_state(tab_id: u32) -> Option<PageWithState> {
    {
        let _guard = paging_lock().lock().ok();
        let entries = read_archive_map();
        if let Some(bytes) = entries.get(&tab_id) {
            return decode_page_with_state(bytes);
        }
    }
    let bytes = std::fs::read(page_file(tab_id)).ok()?;
    decode_page_with_state(&bytes)
}

pub fn remove_page(tab_id: u32) {
    {
        let _guard = paging_lock().lock().ok();
        let mut entries = read_archive_map();
        if entries.remove(&tab_id).is_some() {
            let _ = write_archive_map(&entries);
        }
    }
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
    fn data_dir_resolves_portable_and_platform_locations() {
        let exe = Path::new("/apps/jupiter");
        let temp = Path::new("/tmp");
        assert_eq!(
            resolve_data_dir(
                true,
                Some(exe),
                Some("/local"),
                Some("/xdg"),
                Some("/home"),
                temp,
                true
            ),
            exe.join("data")
        );
        assert_eq!(
            resolve_data_dir(
                false,
                Some(exe),
                Some("/local"),
                Some("/xdg"),
                Some("/home"),
                temp,
                false
            ),
            Path::new("/local").join("JupiterRust")
        );
        assert_eq!(
            resolve_data_dir(false, None, None, Some("/xdg"), Some("/home"), temp, true),
            Path::new("/xdg").join("JupiterRust")
        );
        assert_eq!(
            resolve_data_dir(false, None, None, None, Some("/home"), temp, true),
            Path::new("/home")
                .join(".local")
                .join("share")
                .join("JupiterRust")
        );
        assert_eq!(
            resolve_data_dir(false, None, None, None, None, temp, false),
            temp.join("JupiterRust")
        );
        assert_eq!(
            resolve_data_dir(true, None, Some("/local"), None, None, temp, false),
            Path::new("/local").join("JupiterRust")
        );
    }

    #[test]
    fn theme_preset_parse_format_and_normalization() {
        let mut cfg = Config::default();
        assert_eq!(cfg.theme_preset, "");
        cfg.theme_preset = "bosque".to_string();
        cfg.theme_override = crate::page_theme::parse_theme_override("accent=#112233\n");
        let formatted = format_config(&cfg);
        assert!(formatted.contains("\ntheme_preset=bosque\n"));
        assert_eq!(parse_config(&formatted).theme_preset, "bosque");
        assert!(!formatted.contains("theme_override"));
        assert!(!formatted.contains("theme.conf"));
        assert!(!formatted.contains("#112233"));
        assert_eq!(
            parse_config("theme_preset= BOSQUE \n").theme_preset,
            "bosque"
        );
        assert_eq!(parse_config("theme_preset=\n").theme_preset, "");
        assert_eq!(parse_config("theme_preset=ninguno\n").theme_preset, "");
        assert_eq!(parse_config("theme_preset=no-existe\n").theme_preset, "");
        assert_eq!(
            parse_config("theme_preset=bosque\ntheme_preset=no-existe\n").theme_preset,
            "bosque"
        );
        assert_eq!(
            normalize_theme_preset("Noche-OLED"),
            Some("noche-oled".to_string())
        );
        assert_eq!(normalize_theme_preset(""), Some(String::new()));
        assert_eq!(normalize_theme_preset("ninguno"), Some(String::new()));
        assert_eq!(normalize_theme_preset("nada"), None);
    }

    #[test]
    fn language_config_roundtrip_and_lang_resolution() {
        let cfg = Config::default();
        assert_eq!(cfg.lang().code, "es");
        let text = format_config(&cfg);
        assert!(text.contains("\nlanguage=es\n"));
        assert_eq!(parse_config("language=en").language, "en");
        assert_eq!(parse_config("language=ru-RU").language, "ru");
        assert_eq!(parse_config("language=auto").language, "auto");
        assert_eq!(parse_config("language=inventado").language, "es");
        let cfg = Config {
            language: "en".into(),
            ..Config::default()
        };
        assert_eq!(cfg.lang().code, "en");
        let roundtrip = parse_config(&format_config(&cfg));
        assert_eq!(roundtrip.language, "en");
        assert_eq!(roundtrip.lang().code, "en");
    }

    #[test]
    fn https_only_config_and_url_upgrade_rules() {
        let mut cfg = Config::default();
        assert!(!cfg.https_only);
        cfg.https_only = true;
        let formatted = format_config(&cfg);
        assert!(formatted.contains("\nhttps_only=1\n"));
        assert!(parse_config(&formatted).https_only);
        assert!(!parse_config("https_only=0").https_only);
        assert!(parse_config("https_only=si").https_only);

        assert_eq!(
            https_upgrade_url("http://example.com/a?b=1#x", true).as_deref(),
            Some("https://example.com/a?b=1#x")
        );
        assert_eq!(
            https_upgrade_url("HTTP://EXAMPLE.COM:8080/x", true).as_deref(),
            Some("https://EXAMPLE.COM:8080/x")
        );
        assert_eq!(
            https_upgrade_url("http://user:pass@example.com/", true).as_deref(),
            Some("https://user:pass@example.com/")
        );
        assert_eq!(
            https_upgrade_url("http://8.8.8.8/", true).as_deref(),
            Some("https://8.8.8.8/")
        );
        assert_eq!(https_upgrade_url("http://example.com/", false), None);
        assert_eq!(https_upgrade_url("https://example.com/", true), None);
        for local in [
            "http://localhost/",
            "http://localhost:8080/x",
            "http://app.localhost/",
            "http://router.local/",
            "http://127.0.0.1:8080/",
            "http://[::1]:8080/",
            "http://10.0.0.5/",
            "http://172.16.3.4/",
            "http://192.168.1.10/",
            "http://169.254.1.1/",
            "http://0.0.0.0/",
            "http:///sin-host",
        ] {
            assert_eq!(https_upgrade_url(local, true), None, "{local}");
        }
    }

    #[test]
    fn clean_place_trims_controls_and_limits_length() {
        assert_eq!(clean_place("  Madrid \n"), "Madrid");
        assert_eq!(clean_place("Santiago\tde   Chile"), "Santiago de Chile");
        assert_eq!(clean_place("Caracas\r\nVenezuela"), "Caracas Venezuela");
        let long = "a".repeat(80);
        assert_eq!(clean_place(&long).chars().count(), 64);
        let parsed = parse_config("weather_enabled=1\nweather_place=  Buenos   Aires \n");
        assert!(parsed.weather_enabled);
        assert_eq!(parsed.weather_place, "Buenos Aires");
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
        let cfg = Config {
            memory_saver: false,
            sleep_after_secs: 120,
            min_free_mb: 0,
            sleep_never: vec!["banco.es".to_string(), "ejemplo.com".to_string()],
            show_bookmarks_bar: false,
            search_engine: "duckduckgo".to_string(),
            shields_enabled: false,
            shields_allowlist: vec!["ejemplo.com".to_string(), "banco.es".to_string()],
            cosmetic_filters: false,
            scriptlets: false,
            cookie_notices: false,
            accent: "rose".to_string(),
            page_theme: "sunset".to_string(),
            theme_preset: "bosque".to_string(),
            mica: true,
            weather_enabled: true,
            weather_place: "Santiago de Chile".to_string(),
            ..Config::default()
        };
        let parsed = parse_config(&format_config(&cfg));
        assert!(!parsed.memory_saver);
        assert_eq!(parsed.sleep_after_secs, 120);
        assert_eq!(parsed.min_free_mb, 0);
        assert_eq!(parsed.sleep_never, vec!["banco.es", "ejemplo.com"]);
        assert!(!parsed.show_bookmarks_bar);
        assert_eq!(parsed.search_engine, "duckduckgo");
        assert!(!parsed.shields_enabled);
        assert_eq!(parsed.shields_allowlist, vec!["banco.es", "ejemplo.com"]);
        assert!(!parsed.cosmetic_filters);
        assert!(!parsed.scriptlets);
        assert!(!parsed.cookie_notices);
        assert_eq!(parsed.accent, "rose");
        assert_eq!(parsed.page_theme, "sunset");
        assert_eq!(parsed.theme_preset, "bosque");
        assert!(parsed.mica);
        assert!(parsed.weather_enabled);
        assert_eq!(parsed.weather_place, "Santiago de Chile");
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
        assert_eq!(normalize_search_engine(" DDG "), Some("duckduckgo".to_string()));
        assert_eq!(normalize_search_engine("Bing"), Some("bing".to_string()));
        assert_eq!(normalize_search_engine("yahoo"), None);

        let allow = parse_config(
            "shields_allowlist=https://www.Ejemplo.com/ruta, mal dominio, ejemplo.com, sub.banco.es\n",
        );
        assert_eq!(allow.shields_allowlist, vec!["ejemplo.com", "sub.banco.es"]);
        let never = parse_config("sleep_never=Example.com, sub.banco.es, mal dominio\n");
        assert_eq!(never.sleep_never, vec!["example.com", "sub.banco.es"]);
        assert!(url_in_domains("https://www.example.com/x", &never.sleep_never));
        assert!(url_in_domains("https://app.sub.banco.es/", &never.sleep_never));
        assert!(!url_in_domains("https://example.org/", &never.sleep_never));
        assert!(!url_in_domains("", &never.sleep_never));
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

    #[test]
    fn page_snapshot_and_single_archive_roundtrip() {
        let snap = r#"{"scrollX":0,"scrollY":321,"controls":[{"i":0,"tag":"input","type":"text","value":"hola"}]}"#;
        let bytes = encode_page_with_state(
            "Formulario",
            "https://example.com/form",
            &["https://example.com/form".to_string()],
            0,
            Some(snap),
        );
        assert_eq!(&bytes[..2], &[0x1f, 0x8b]);
        let (t, u, h, i, s) = decode_page_with_state(&bytes).unwrap();
        assert_eq!(t, "Formulario");
        assert_eq!(u, "https://example.com/form");
        assert_eq!(h.len(), 1);
        assert_eq!(i, 0);
        assert_eq!(s.as_deref(), Some(snap));
        let legacy = decode_page(&bytes).unwrap();
        assert_eq!(legacy.1, "https://example.com/form");

        let mut map = HashMap::new();
        map.insert(
            2u32,
            format_page_with_state("A", "https://a.test/", &[], 0, None).into_bytes(),
        );
        map.insert(
            9u32,
            format_page_with_state("B", "https://b.test/", &[], 0, Some(snap)).into_bytes(),
        );
        let archive = encode_archive(&map);
        assert_eq!(&archive[..2], &[0x1f, 0x8b]);
        assert!(archive.len() < 700);
        let decoded = decode_archive(&archive);
        assert_eq!(decoded.len(), 2);
        let (bt, bu, _, _, bs) = decode_page_with_state(&decoded[&9]).unwrap();
        assert_eq!((bt.as_str(), bu.as_str()), ("B", "https://b.test/"));
        assert_eq!(bs.as_deref(), Some(snap));
        assert!(decode_archive(b"basura").is_empty());
    }
}
