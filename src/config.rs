//! Configuración del usuario y "paginación" de pestañas a disco (Memory Saver).
//!
//! Archivo de configuración: `%LOCALAPPDATA%\JupiterRust\config.txt` (clave=valor):
//!   memory_saver=1        activa dormir pestañas inactivas
//!   sleep_after_secs=300  segundos de inactividad antes de dormir (0 = nunca)
//!
//! Páginas de pestañas dormidas: `%LOCALAPPDATA%\JupiterRust\paging\tab-<id>.page`
//! (título + URL; la pestaña se "pagina" a disco y se destruye su proceso renderer).

use std::path::PathBuf;

#[derive(Clone)]
pub struct Config {
    pub memory_saver: bool,
    pub sleep_after_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            memory_saver: true,
            sleep_after_secs: 300,
        }
    }
}

pub fn data_dir() -> PathBuf {
    match std::env::var("LOCALAPPDATA") {
        Ok(d) if !d.is_empty() => PathBuf::from(d).join("JupiterRust"),
        _ => std::env::temp_dir().join("JupiterRust"),
    }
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
             memory_saver=1\n\
             sleep_after_secs=300\n",
        );
        return cfg;
    }
    if let Ok(text) = std::fs::read_to_string(&path) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "memory_saver" => {
                    cfg.memory_saver = matches!(
                        v.to_ascii_lowercase().as_str(),
                        "1" | "true" | "on" | "si" | "sí" | "yes"
                    );
                }
                "sleep_after_secs" => {
                    if let Ok(n) = v.parse::<u64>() {
                        cfg.sleep_after_secs = n;
                    }
                }
                _ => {}
            }
        }
    }
    cfg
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
