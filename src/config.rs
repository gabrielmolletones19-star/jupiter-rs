//! Configuración del usuario y "paginación" de pestañas a disco (Memory Saver).
//!
//! Archivo de configuración: `%LOCALAPPDATA%\JupiterRust\config.txt` (clave=valor):
//!   memory_saver=1        activa dormir pestañas inactivas
//!   sleep_after_secs=300  segundos de inactividad antes de dormir (0 = nunca)
//!   show_bookmarks_bar=1  muestra la barra de marcadores (Ctrl+Mayús+B la alterna)
//!
//! Sesión entre arranques: `%LOCALAPPDATA%\JupiterRust\session.txt`
//! (índice activo + URLs de las pestañas y si estaban fijadas).
//!
//! Páginas de pestañas dormidas: `%LOCALAPPDATA%\JupiterRust\paging\tab-<id>.page`
//! (título + URL; la pestaña se "pagina" a disco y se destruye su proceso renderer).

use std::path::PathBuf;

#[derive(Clone)]
pub struct Config {
    pub memory_saver: bool,
    pub sleep_after_secs: u64,
    pub show_bookmarks_bar: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            memory_saver: true,
            sleep_after_secs: 300,
            show_bookmarks_bar: true,
        }
    }
}

fn parse_bool(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on" | "si" | "sí" | "yes"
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
        let _ = std::fs::write(
            &path,
            "# Jupiter Rust - configuracion\n\
             # memory_saver=1 activa el ahorro de RAM (dormir pestanas inactivas)\n\
             # sleep_after_secs: segundos de inactividad antes de dormir (0 = nunca)\n\
             # show_bookmarks_bar=1 muestra la barra de marcadores (Ctrl+Mayus+B)\n\
             memory_saver=1\n\
             sleep_after_secs=300\n\
             show_bookmarks_bar=1\n",
        );
        return cfg;
    }
    if let Ok(text) = std::fs::read_to_string(&path) {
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
                "show_bookmarks_bar" => cfg.show_bookmarks_bar = parse_bool(v),
                _ => {}
            }
        }
    }
    cfg
}

/// Escribe la configuración completa (se llama al alternar opciones desde la UI).
pub fn save(cfg: &Config) -> std::io::Result<()> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let text = format!(
        "# Jupiter Rust - configuracion\n\
         # memory_saver=1 activa el ahorro de RAM (dormir pestanas inactivas)\n\
         # sleep_after_secs: segundos de inactividad antes de dormir (0 = nunca)\n\
         # show_bookmarks_bar=1 muestra la barra de marcadores (Ctrl+Mayus+B)\n\
         memory_saver={}\n\
         sleep_after_secs={}\n\
         show_bookmarks_bar={}\n",
        cfg.memory_saver as u8, cfg.sleep_after_secs, cfg.show_bookmarks_bar as u8
    );
    std::fs::write(dir.join("config.txt"), text)
}

pub fn page_file(tab_id: u32) -> PathBuf {
    paging_dir().join(format!("tab-{tab_id}.page"))
}

/// Escribe la página de una pestaña dormida: título, URL actual, índice del historial
/// y la pila de URLs visitadas (para que atrás/adelante sobrevivan a dormir la pestaña).
pub fn write_page(
    tab_id: u32,
    title: &str,
    url: &str,
    history: &[String],
    history_idx: usize,
) -> std::io::Result<()> {
    std::fs::create_dir_all(paging_dir())?;
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let mut text = format!("{}\n{}\n{}\n", clean(title), clean(url), history_idx);
    for h in history {
        text.push_str(&clean(h));
        text.push('\n');
    }
    std::fs::write(page_file(tab_id), text)
}

/// Lee la página paginada de una pestaña dormida.
pub fn read_page(tab_id: u32) -> Option<(String, String, Vec<String>, usize)> {
    let text = std::fs::read_to_string(page_file(tab_id)).ok()?;
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("").to_string();
    let url = lines.next().unwrap_or("").to_string();
    let idx_line = lines.next().unwrap_or("");
    let history: Vec<String> = lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.to_string())
        .collect();
    let history_idx = idx_line.parse::<usize>().unwrap_or(0);
    Some((title, url, history, history_idx))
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
}
