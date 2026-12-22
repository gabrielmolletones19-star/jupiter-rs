//! Importación del historial de otros navegadores instalados en el equipo.
//!
//! Lee en solo lectura la base SQLite de Chrome/Chromium/Edge/Brave (`History`, tabla `urls`,
//! `last_visit_time` en microsegundos desde 1601-01-01 UTC) o de Firefox (`places.sqlite`,
//! tabla `moz_places`, `last_visit_date` en microsegundos Unix). Si el navegador está abierto y
//! bloquea la base, se copia a una carpeta temporal (con su `-wal` si existe) y se lee la copia.
//! Solo se importan URLs `http`/`https`; la fusión conserva por URL la visita más reciente.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{Connection, OpenFlags};

use crate::history::{HistoryEntry, import_entries};

/// Prefijo de las acciones internas de importación (`?browser=chrome|edge|brave|firefox` o `/file`).
pub const IMPORT_URL: &str = "https://jupiter.invalid/history/import";

/// Segundos entre 1601-01-01 UTC (época de Windows/Chromium) y 1970-01-01 UTC (época Unix).
const CHROMIUM_EPOCH_DIFF_SECS: i64 = 11_644_473_600;
/// Máximo de filas que se leen de la base del otro navegador.
const MAX_ROWS: i64 = 2000;

/// Navegador del que se puede importar el historial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser {
    Chrome,
    Edge,
    Brave,
    Firefox,
}

impl Browser {
    pub fn from_query(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "chrome" | "chromium" => Some(Self::Chrome),
            "edge" => Some(Self::Edge),
            "brave" => Some(Self::Brave),
            "firefox" => Some(Self::Firefox),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chrome => "Chrome",
            Self::Edge => "Edge",
            Self::Brave => "Brave",
            Self::Firefox => "Firefox",
        }
    }
}

/// Microsegundos desde 1601-01-01 UTC (Chromium) → segundos Unix (satura a 0).
pub fn unix_from_chromium_time(micros: i64) -> u64 {
    let secs = micros / 1_000_000 - CHROMIUM_EPOCH_DIFF_SECS;
    secs.max(0) as u64
}

/// Microsegundos Unix (Firefox `last_visit_date`) → segundos Unix (satura a 0).
pub fn unix_from_firefox_time(micros: i64) -> u64 {
    (micros / 1_000_000).max(0) as u64
}

fn is_web_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// Directorios raíz donde viven las bases de historial de cada navegador.
///
/// - Chromium (Chrome/Edge/Brave): `<LocalAppData>/<vendor>/User Data` en Windows y
///   `<home>/.config/<vendor>` en Linux; ahí cuelgan `Default/History`, `Profile N/History`.
/// - Firefox: `<AppData>/Mozilla/Firefox/Profiles` en Windows y `<home>/.mozilla/firefox` en
///   Linux; ahí cuelgan `<perfil>/places.sqlite`.
pub fn search_roots(
    browser: Browser,
    local_appdata: Option<&Path>,
    appdata: Option<&Path>,
    home: Option<&Path>,
) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    match browser {
        Browser::Chrome => {
            if let Some(base) = local_appdata {
                roots.push(base.join("Google").join("Chrome").join("User Data"));
                roots.push(base.join("Chromium").join("User Data"));
            }
            if let Some(home) = home {
                roots.push(home.join(".config").join("google-chrome"));
                roots.push(home.join(".config").join("chromium"));
            }
        }
        Browser::Edge => {
            if let Some(base) = local_appdata {
                roots.push(base.join("Microsoft").join("Edge").join("User Data"));
            }
            if let Some(home) = home {
                roots.push(home.join(".config").join("microsoft-edge"));
            }
        }
        Browser::Brave => {
            if let Some(base) = local_appdata {
                roots.push(base.join("BraveSoftware").join("Brave-Browser").join("User Data"));
            }
            if let Some(home) = home {
                roots.push(home.join(".config").join("BraveSoftware").join("Brave-Browser"));
            }
        }
        Browser::Firefox => {
            if let Some(base) = appdata {
                roots.push(base.join("Mozilla").join("Firefox").join("Profiles"));
            }
            if let Some(home) = home {
                roots.push(home.join(".mozilla").join("firefox"));
            }
        }
    }
    roots
}

fn history_file_name(browser: Browser) -> &'static str {
    match browser {
        Browser::Firefox => "places.sqlite",
        _ => "History",
    }
}

fn newest_in(root: &Path, file_name: &str, depth: u8) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let candidate = if depth > 0 {
            // Un nivel más: p. ej. `Default/History` o `<perfil>/places.sqlite`.
            let child = path.join(file_name);
            if child.is_file() {
                Some(child)
            } else {
                // Algunos perfiles de Firefox van un nivel más (a veces hay subcarpetas).
                newest_in(&path, file_name, depth - 1)
            }
        } else {
            None
        };
        let Some(candidate) = candidate else {
            continue;
        };
        let modified = std::fs::metadata(&candidate)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
            best = Some((modified, candidate));
        }
    }
    best.map(|(_, path)| path)
}

/// Busca la base de historial más reciente de `browser` dentro de los directorios dados
/// (`Default/History`, `Profile N/History` o `<perfil>/places.sqlite`).
pub fn find_history_file_in(
    browser: Browser,
    local_appdata: Option<&Path>,
    appdata: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let file_name = history_file_name(browser);
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for root in search_roots(browser, local_appdata, appdata, home) {
        if !root.is_dir() {
            continue;
        }
        // Chromium: el perfil está justo debajo de User Data (Default, Profile 1...).
        // Firefox: el perfil está justo debajo de Profiles (xxxx.default-release...).
        let Some(candidate) = newest_in(&root, file_name, 1) else {
            continue;
        };
        let modified = std::fs::metadata(&candidate)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
            best = Some((modified, candidate));
        }
    }
    best.map(|(_, path)| path)
}

/// Busca la base de historial más reciente usando el entorno real del proceso.
pub fn find_history_file(browser: Browser) -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    find_history_file_in(browser, local.as_deref(), appdata.as_deref(), home.as_deref())
}

static COPY_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cleanup_copy(db: &Path) {
    let _ = std::fs::remove_file(db);
    let _ = std::fs::remove_file(PathBuf::from(format!("{}-wal", db.display())));
    let _ = std::fs::remove_file(PathBuf::from(format!("{}-shm", db.display())));
    let _ = std::fs::remove_file(PathBuf::from(format!("{}-journal", db.display())));
}

/// Abre la base en solo lectura; si el navegador la tiene bloqueada, trabaja sobre una copia
/// temporal (con su `-wal` si existe). `cleanup` indica si hay que borrar la copia al terminar.
fn open_readable(path: &Path) -> Result<(Connection, Option<PathBuf>), String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    if let Ok(conn) = Connection::open_with_flags(path, flags) {
        let _ = conn.busy_timeout(std::time::Duration::from_millis(300));
        if conn
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .is_ok()
        {
            return Ok((conn, None));
        }
    }
    let n = COPY_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!(
        "jupiter-history-{}-{}.sqlite",
        std::process::id(),
        n
    ));
    std::fs::copy(path, &tmp)
        .map_err(|_| "no se pudo leer la base de datos del historial (¿está bloqueada?)".to_string())?;
    let wal_src = PathBuf::from(format!("{}-wal", path.display()));
    if wal_src.is_file() {
        let _ = std::fs::copy(
            &wal_src,
            PathBuf::from(format!("{}-wal", tmp.display())),
        );
    }
    match Connection::open(&tmp) {
        Ok(conn) => Ok((conn, Some(tmp))),
        Err(_) => {
            cleanup_copy(&tmp);
            Err("no se pudo abrir la copia de la base de datos del historial".to_string())
        }
    }
}

fn with_db<T>(path: &Path, f: impl FnOnce(&Connection) -> Result<T, String>) -> Result<T, String> {
    let (conn, copy) = open_readable(path)?;
    let result = f(&conn);
    drop(conn);
    if let Some(copy) = copy {
        cleanup_copy(&copy);
    }
    result
}

fn read_chromium_conn(conn: &Connection) -> Result<Vec<HistoryEntry>, String> {
    let mut stmt = conn
        .prepare("SELECT url, title, last_visit_time FROM urls WHERE last_visit_time > 0 AND (url LIKE 'http://%' OR url LIKE 'https://%') ORDER BY last_visit_time DESC LIMIT ?1")
        .map_err(|_| "la base no tiene la tabla de historial de Chromium (urls)".to_string())?;
    let rows = stmt
        .query_map([MAX_ROWS], |row| {
            let url: String = row.get(0)?;
            let title: Option<String> = row.get(1)?;
            let visited: i64 = row.get(2)?;
            Ok((url, title.unwrap_or_default(), visited))
        })
        .map_err(|_| "no se pudo leer la tabla de historial".to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let (url, title, visited) = row.map_err(|_| "fila de historial ilegible".to_string())?;
        let url = url.trim();
        if !is_web_url(url) {
            continue;
        }
        out.push(HistoryEntry {
            url: url.to_string(),
            title: title.trim().to_string(),
            visited_at: unix_from_chromium_time(visited),
        });
    }
    Ok(out)
}

fn read_firefox_conn(conn: &Connection) -> Result<Vec<HistoryEntry>, String> {
    let mut stmt = conn
        .prepare("SELECT url, title, last_visit_date FROM moz_places WHERE last_visit_date IS NOT NULL AND (url LIKE 'http://%' OR url LIKE 'https://%') ORDER BY last_visit_date DESC LIMIT ?1")
        .map_err(|_| "la base no tiene la tabla de historial de Firefox (moz_places)".to_string())?;
    let rows = stmt
        .query_map([MAX_ROWS], |row| {
            let url: String = row.get(0)?;
            let title: Option<String> = row.get(1)?;
            let visited: i64 = row.get(2)?;
            Ok((url, title.unwrap_or_default(), visited))
        })
        .map_err(|_| "no se pudo leer la tabla de historial".to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let (url, title, visited) = row.map_err(|_| "fila de historial ilegible".to_string())?;
        let url = url.trim();
        if !is_web_url(url) {
            continue;
        }
        out.push(HistoryEntry {
            url: url.to_string(),
            title: title.trim().to_string(),
            visited_at: unix_from_firefox_time(visited),
        });
    }
    Ok(out)
}

/// Lee el historial de una base de Chrome/Chromium/Edge/Brave.
pub fn read_chromium_history(path: &Path) -> Result<Vec<HistoryEntry>, String> {
    with_db(path, read_chromium_conn)
}

/// Lee el historial de una base `places.sqlite` de Firefox.
pub fn read_firefox_history(path: &Path) -> Result<Vec<HistoryEntry>, String> {
    with_db(path, read_firefox_conn)
}

/// Detecta por sus tablas si la base es de Chromium o Firefox y devuelve sus visitas.
pub fn read_any_history(path: &Path) -> Result<Vec<HistoryEntry>, String> {
    with_db(path, |conn| {
        let has_table = |name: &str| -> bool {
            conn.query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [name],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false)
        };
        if has_table("moz_places") {
            read_firefox_conn(conn)
        } else if has_table("urls") {
            read_chromium_conn(conn)
        } else {
            Err("la base no parece el historial de Chrome, Edge, Brave o Firefox".to_string())
        }
    })
}

/// Importa el historial de un archivo de base de datos al historial de Jupiter.
/// Devuelve `(visitas nuevas, ya existentes/omitidas)`.
pub fn import_from_path(path: &Path) -> Result<(usize, usize), String> {
    let entries = read_any_history(path)?;
    if entries.is_empty() {
        return Err("la base del historial no tiene visitas web que importar".to_string());
    }
    Ok(import_entries(entries))
}

/// Importa el historial más reciente de `browser` (usando el entorno real del proceso).
pub fn import_from_browser(browser: Browser) -> Result<(usize, usize), String> {
    let Some(path) = find_history_file(browser) else {
        return Err(format!(
            "no se encontró el historial de {} en este equipo",
            browser.label()
        ));
    };
    import_from_path(&path)
}

/// `true` si la URL es una acción interna de importación de historial.
pub fn is_import_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(IMPORT_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#') || rest.starts_with('/')
}

/// `true` si la URL pide el diálogo nativo para elegir un archivo de historial.
pub fn is_file_import(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(IMPORT_URL) else {
        return false;
    };
    rest == "/file" || rest.starts_with("/file?") || rest.starts_with("/file#")
}

/// Extrae `?browser=<id>` de una URL de importación.
pub fn browser_from_url(url: &str) -> Option<Browser> {
    let rest = url.strip_prefix(IMPORT_URL)?;
    let query = rest.split_once('?')?.1;
    let pairs = crate::html::parse_query(query);
    let value = pairs
        .iter()
        .find(|(key, _)| key == "browser")
        .map(|(_, value)| value.as_str())?;
    Browser::from_query(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(name: &str) -> PathBuf {
        let n = COPY_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("jupiter-hist-test-{}-{}-{}.sqlite", std::process::id(), name, n))
    }

    #[test]
    fn timestamps_convert_to_unix_seconds() {
        assert_eq!(unix_from_chromium_time(CHROMIUM_EPOCH_DIFF_SECS * 1_000_000), 0);
        assert_eq!(
            unix_from_chromium_time((CHROMIUM_EPOCH_DIFF_SECS + 1000) * 1_000_000 + 500_000),
            1000
        );
        assert_eq!(unix_from_chromium_time(-5), 0);
        assert_eq!(unix_from_firefox_time(1_700_000_000 * 1_000_000 + 999), 1_700_000_000);
        assert_eq!(unix_from_firefox_time(-1), 0);
    }

    #[test]
    fn search_roots_cover_windows_and_linux_paths() {
        let local = Path::new("/local");
        let appdata = Path::new("/appdata");
        let home = Path::new("/home/ana");
        let chrome = search_roots(Browser::Chrome, Some(local), Some(appdata), Some(home));
        assert!(chrome.contains(&local.join("Google").join("Chrome").join("User Data")));
        assert!(chrome.contains(&home.join(".config").join("google-chrome")));
        let edge = search_roots(Browser::Edge, Some(local), Some(appdata), Some(home));
        assert!(edge.contains(&local.join("Microsoft").join("Edge").join("User Data")));
        let brave = search_roots(Browser::Brave, Some(local), Some(appdata), Some(home));
        assert!(brave.contains(&local.join("BraveSoftware").join("Brave-Browser").join("User Data")));
        let firefox = search_roots(Browser::Firefox, Some(local), Some(appdata), Some(home));
        assert!(firefox.contains(&appdata.join("Mozilla").join("Firefox").join("Profiles")));
        assert!(firefox.contains(&home.join(".mozilla").join("firefox")));
        assert_eq!(Browser::from_query("Brave"), Some(Browser::Brave));
        assert_eq!(Browser::from_query("chromium"), Some(Browser::Chrome));
        assert_eq!(Browser::from_query("opera"), None);
    }

    #[test]
    fn reads_chromium_and_firefox_databases_and_ignores_non_web_urls() {
        let chrome_path = temp_db("chrome");
        {
            let conn = Connection::open(&chrome_path).unwrap();
            conn.execute_batch("CREATE TABLE urls (url TEXT, title TEXT, last_visit_time INTEGER);").unwrap();
            let base = (CHROMIUM_EPOCH_DIFF_SECS + 1_700_000_000) * 1_000_000;
            conn.execute(
                "INSERT INTO urls VALUES (?1, ?2, ?3), (?4, ?5, ?6), (?7, ?8, ?9)",
                rusqlite::params![
                    "https://example.com/a",
                    "Ejemplo A",
                    base + 2_000_000,
                    "chrome://settings",
                    "Ajustes",
                    base + 3_000_000,
                    "http://example.org/",
                    "",
                    base
                ],
            )
            .unwrap();
        }
        let chrome = read_chromium_history(&chrome_path).unwrap();
        assert_eq!(chrome.len(), 2);
        assert_eq!(chrome[0].url, "https://example.com/a");
        assert_eq!(chrome[0].title, "Ejemplo A");
        assert_eq!(chrome[0].visited_at, 1_700_000_002);
        assert_eq!(chrome[1].url, "http://example.org/");
        assert_eq!(chrome[1].visited_at, 1_700_000_000);

        let ff_path = temp_db("firefox");
        {
            let conn = Connection::open(&ff_path).unwrap();
            conn.execute_batch("CREATE TABLE moz_places (url TEXT, title TEXT, last_visit_date INTEGER);").unwrap();
            conn.execute(
                "INSERT INTO moz_places VALUES (?1, ?2, ?3), (?4, ?5, NULL), (?6, ?7, ?8)",
                rusqlite::params![
                    "https://mozilla.org/",
                    "Mozilla",
                    1_700_000_010_000_000_i64,
                    "https://sin-fecha.example/",
                    "Sin fecha",
                    "about:blank",
                    "Interno",
                    1_700_000_020_000_000_i64
                ],
            )
            .unwrap();
        }
        let ff = read_firefox_history(&ff_path).unwrap();
        assert_eq!(ff.len(), 1);
        assert_eq!(ff[0].url, "https://mozilla.org/");
        assert_eq!(ff[0].visited_at, 1_700_000_010);

        assert_eq!(read_any_history(&chrome_path).unwrap().len(), 2);
        assert_eq!(read_any_history(&ff_path).unwrap().len(), 1);

        let junk = temp_db("junk");
        {
            let conn = Connection::open(&junk).unwrap();
            conn.execute_batch("CREATE TABLE otra (x TEXT);").unwrap();
        }
        assert!(read_any_history(&junk).is_err());
        let _ = std::fs::remove_file(&chrome_path);
        let _ = std::fs::remove_file(&ff_path);
        let _ = std::fs::remove_file(&junk);
    }

    #[test]
    fn finds_newest_history_file_per_browser() {
        let base = std::env::temp_dir().join(format!("jupiter-hist-find-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let local = base.join("local");
        let appdata = base.join("appdata");
        let chrome_root = local.join("Google").join("Chrome").join("User Data");
        let default_dir = chrome_root.join("Default");
        let profile_dir = chrome_root.join("Profile 1");
        std::fs::create_dir_all(&default_dir).unwrap();
        std::fs::create_dir_all(&profile_dir).unwrap();
        let old = default_dir.join("History");
        let new = profile_dir.join("History");
        std::fs::write(&old, b"x").unwrap();
        std::fs::write(&new, b"x").unwrap();
        let f = std::fs::File::options().write(true).open(&old).unwrap();
        f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            .unwrap();
        let f = std::fs::File::options().write(true).open(&new).unwrap();
        f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(2_000))
            .unwrap();
        assert_eq!(
            find_history_file_in(Browser::Chrome, Some(&local), Some(&appdata), None),
            Some(new)
        );
        assert_eq!(
            find_history_file_in(Browser::Edge, Some(&local), Some(&appdata), None),
            None
        );
        let ff_dir = appdata
            .join("Mozilla")
            .join("Firefox")
            .join("Profiles")
            .join("abc.default-release");
        std::fs::create_dir_all(&ff_dir).unwrap();
        let places = ff_dir.join("places.sqlite");
        std::fs::write(&places, b"x").unwrap();
        assert_eq!(
            find_history_file_in(Browser::Firefox, Some(&local), Some(&appdata), None),
            Some(places)
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn import_urls_parse_actions() {
        assert!(is_import_action(IMPORT_URL));
        assert!(is_import_action("https://jupiter.invalid/history/import?browser=chrome"));
        assert!(is_import_action("https://jupiter.invalid/history/import/file"));
        assert!(!is_import_action("https://example.com/history/import"));
        assert!(is_file_import("https://jupiter.invalid/history/import/file"));
        assert!(!is_file_import(IMPORT_URL));
        assert_eq!(
            browser_from_url("https://jupiter.invalid/history/import?browser=brave"),
            Some(Browser::Brave)
        );
        assert_eq!(
            browser_from_url("https://jupiter.invalid/history/import?browser=firefox&x=1"),
            Some(Browser::Firefox)
        );
        assert_eq!(browser_from_url(IMPORT_URL), None);
    }
}
