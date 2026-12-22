//! Descargas nativas compartidas: guarda los archivos en la carpeta Descargas del
//! usuario con nombre saneado y único, mantiene el estado en memoria y sirve la página
//! interna `Descargas`. Sin dependencias de CEF ni de la UI.
//!
//! El `DownloadHandler` de CEF (en `client.rs` del binario) llama a `begin_download` en
//! `on_before_download` (sin diálogo "Guardar como") y a `update_download` en
//! `on_download_updated`. La página interna se renderiza bajo demanda (`data:`), sin red.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::config::Config;

/// Título de la página interna (también el de la pestaña).
pub const TITLE: &str = "Descargas";

/// URL interna que abre la página de Descargas.
pub const OPEN_URL: &str = "https://jupiter.invalid/downloads";
/// Base de las acciones de la página de Descargas (`open?id=N`, `folder?id=N`, `dir`, `clear`).
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/downloads/";

/// `true` si la URL es la página de Descargas (no sus acciones `/open`, `/clear`...).
pub fn is_page_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(OPEN_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

/// Acción pedida desde la página de Descargas (se intercepta en `on_before_browse`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadAction {
    /// Abre el archivo completado con la aplicación del sistema (los PDF con su visor externo).
    Open(u32),
    /// Abre la carpeta que contiene el archivo completado.
    OpenFolder(u32),
    /// Abre la carpeta de Descargas del usuario.
    OpenDir,
    /// Vacía la lista de descargas de la sesión (no borra archivos del disco).
    Clear,
    /// Pausa una descarga en curso.
    Pause(u32),
    /// Reanuda una descarga pausada.
    Resume(u32),
    /// Cancela una descarga en curso o pausada.
    Cancel(u32),
}

/// Interpreta `https://jupiter.invalid/downloads/...`. Devuelve `None` si no es una acción.
pub fn parse_action(url: &str) -> Option<DownloadAction> {
    let rest = url.strip_prefix(ACTION_PREFIX)?;
    if rest == "clear" {
        return Some(DownloadAction::Clear);
    }
    if rest == "dir" {
        return Some(DownloadAction::OpenDir);
    }
    let (path, query) = rest.split_once('?')?;
    let id = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("id="))?
        .parse::<u32>()
        .ok()?;
    match path {
        "open" => Some(DownloadAction::Open(id)),
        "folder" => Some(DownloadAction::OpenFolder(id)),
        "pause" => Some(DownloadAction::Pause(id)),
        "resume" => Some(DownloadAction::Resume(id)),
        "cancel" => Some(DownloadAction::Cancel(id)),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    InProgress,
    Paused,
    Complete,
    Canceled,
    Interrupted,
}

impl DownloadState {
    pub fn label_for(&self, lang: crate::i18n::Lang) -> &'static str {
        crate::i18n::t(
            lang,
            match self {
                DownloadState::InProgress => "downloads.state_in_progress",
                DownloadState::Paused => "downloads.state_paused",
                DownloadState::Complete => "downloads.state_complete",
                DownloadState::Canceled => "downloads.state_canceled",
                DownloadState::Interrupted => "downloads.state_interrupted",
            },
        )
    }

    pub fn label(&self) -> &'static str {
        self.label_for(crate::i18n::active())
    }
}

#[derive(Debug, Clone)]
pub struct DownloadRecord {
    pub id: u32,
    pub name: String,
    pub url: String,
    pub path: String,
    pub received: i64,
    pub total: i64,
    pub percent: i32,
    pub state: DownloadState,
}

static RECORDS: OnceLock<Mutex<Vec<DownloadRecord>>> = OnceLock::new();
static TAKEN: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();

fn records_lock() -> &'static Mutex<Vec<DownloadRecord>> {
    RECORDS.get_or_init(|| Mutex::new(Vec::new()))
}

fn taken_lock() -> &'static Mutex<HashSet<PathBuf>> {
    TAKEN.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Carpeta de Descargas del usuario (`%USERPROFILE%\Downloads` en Windows,
/// `$HOME/Downloads` en Linux/macOS; respaldo `<data_dir>/downloads`).
pub fn download_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE")
        && !profile.trim().is_empty() {
            return PathBuf::from(profile).join("Downloads");
        }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty() {
            return PathBuf::from(home).join("Downloads");
        }
    crate::config::data_dir().join("downloads")
}

/// Limpia un nombre sugerido por el servidor: sin rutas (`../`), controles ni caracteres
/// inválidos en Windows; conserva la extensión y acota el largo.
pub fn sanitize_filename(suggested: &str) -> String {
    let base = suggested
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(suggested)
        .trim();
    let mut clean: String = base
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    clean = clean.trim_matches([' ', '.']).to_string();
    if clean.is_empty() || clean == "." || clean == ".." {
        return "descarga".to_string();
    }
    // Nombres reservados de Windows (CON, PRN, AUX, NUL, COM1..LPT9).
    let stem_upper = clean
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    let reserved = matches!(
        stem_upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    );
    if reserved {
        clean = format!("_{clean}");
    }
    if clean.chars().count() > 120 {
        let chars: Vec<char> = clean.chars().collect();
        let ext_len = clean
            .rsplit_once('.')
            .map(|(_, e)| e.chars().count() + 1)
            .unwrap_or(0)
            .min(16);
        let keep = 120usize.saturating_sub(ext_len);
        let stem: String = chars[..keep].iter().collect();
        if ext_len > 0 {
            let ext: String = chars[chars.len() - (ext_len - 1)..].iter().collect();
            clean = format!("{stem}.{ext}");
        } else {
            clean = stem;
        }
    }
    clean
}

fn split_name(name: &str) -> (String, String) {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{ext}")),
        _ => (name.to_string(), String::new()),
    }
}

/// Elige `dir/<nombre>` libre añadiendo ` (1)`, ` (2)`… si ya existe o está reservado.
pub fn unique_path_with(
    dir: &Path,
    suggested: &str,
    taken: &HashSet<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> PathBuf {
    let name = sanitize_filename(suggested);
    let (stem, ext) = split_name(&name);
    let mut n = 0u32;
    loop {
        let candidate_name = if n == 0 {
            format!("{stem}{ext}")
        } else {
            format!("{stem} ({n}){ext}")
        };
        let candidate = dir.join(candidate_name);
        if !taken.contains(&candidate) && !exists(&candidate) {
            return candidate;
        }
        n = n.saturating_add(1);
    }
}

/// Registra el comienzo de una descarga y devuelve la ruta final elegida.
pub fn begin_download(id: u32, url: &str, suggested: &str) -> Option<PathBuf> {
    let dir = download_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let mut taken = taken_lock().lock().ok()?;
    let path = unique_path_with(&dir, suggested, &taken, |p| p.exists());
    taken.insert(path.clone());
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| sanitize_filename(suggested));
    let path_str = path.to_string_lossy().into_owned();
    if let Ok(mut records) = records_lock().lock() {
        if let Some(rec) = records.iter_mut().find(|r| r.id == id) {
            rec.name = name;
            rec.url = url.to_string();
            rec.path = path_str;
            rec.state = DownloadState::InProgress;
        } else {
            records.push(DownloadRecord {
                id,
                name,
                url: url.to_string(),
                path: path_str,
                received: 0,
                total: 0,
                percent: 0,
                state: DownloadState::InProgress,
            });
        }
    }
    Some(path)
}

/// Actualiza estado/progreso de una descarga (llamado desde `on_download_updated`).
#[allow(clippy::too_many_arguments)]
pub fn update_download(
    id: u32,
    url: &str,
    suggested: &str,
    received: i64,
    total: i64,
    percent: i32,
    complete: bool,
    canceled: bool,
    interrupted: bool,
    paused: bool,
) {
    let state = if complete {
        DownloadState::Complete
    } else if canceled {
        DownloadState::Canceled
    } else if interrupted {
        DownloadState::Interrupted
    } else if paused {
        DownloadState::Paused
    } else {
        DownloadState::InProgress
    };
    if let Ok(mut records) = records_lock().lock() {
        if let Some(rec) = records.iter_mut().find(|r| r.id == id) {
            rec.url = url.to_string();
            rec.received = received.max(0);
            rec.total = total.max(0);
            rec.percent = percent.clamp(0, 100);
            rec.state = state;
            return;
        }
        let name = sanitize_filename(suggested);
        let dir = download_dir();
        records.push(DownloadRecord {
            id,
            name: name.clone(),
            url: url.to_string(),
            path: dir.join(name).to_string_lossy().into_owned(),
            received: received.max(0),
            total: total.max(0),
            percent: percent.clamp(0, 100),
            state,
        });
    }
}

/// Vacía la lista de descargas registradas en esta sesión (no borra los archivos del disco).
/// Devuelve cuántos registros había. Conserva la reserva de nombres únicos ya usados.
pub fn clear_records() -> usize {
    let Ok(mut records) = records_lock().lock() else {
        return 0;
    };
    let count = records.len();
    records.clear();
    count
}

/// Nombre visible de una descarga registrada.
pub fn download_name(id: u32) -> Option<String> {
    let records = records_lock().lock().ok()?;
    records
        .iter()
        .find(|r| r.id == id)
        .map(|r| r.name.clone())
}

/// Refleja de inmediato la pausa/reanudación local de una descarga en curso (o pausada).
/// Devuelve el nombre si la transición es válida; `on_download_updated` confirmará el estado
/// real que reporte CEF.
pub fn mark_paused(id: u32, paused: bool) -> Option<String> {
    let mut records = records_lock().lock().ok()?;
    let rec = records.iter_mut().find(|r| r.id == id)?;
    if !matches!(rec.state, DownloadState::InProgress | DownloadState::Paused) {
        return None;
    }
    rec.state = if paused {
        DownloadState::Paused
    } else {
        DownloadState::InProgress
    };
    Some(rec.name.clone())
}

/// Refleja de inmediato la cancelación local de una descarga en curso o pausada.
pub fn mark_canceled(id: u32) -> Option<String> {
    let mut records = records_lock().lock().ok()?;
    let rec = records.iter_mut().find(|r| r.id == id)?;
    if !matches!(rec.state, DownloadState::InProgress | DownloadState::Paused) {
        return None;
    }
    rec.state = DownloadState::Canceled;
    Some(rec.name.clone())
}

/// Ruta final de una descarga completada (para abrirla con el visor del sistema).
pub fn completed_path(id: u32) -> Option<PathBuf> {
    let records = records_lock().lock().ok()?;
    let rec = records.iter().find(|r| r.id == id)?;
    if rec.state != DownloadState::Complete || rec.path.trim().is_empty() {
        return None;
    }
    Some(PathBuf::from(&rec.path))
}

/// `true` si la ruta corresponde a un PDF (extensión `.pdf`, sin distinguir mayúsculas).
pub fn is_pdf_path(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

/// Abre un archivo con la aplicación predeterminada del sistema (visor PDF para `.pdf`).
/// En Windows usa `ShellExecuteW("open")`; en Linux/macOS `xdg-open`/`open`.
#[cfg(target_os = "windows")]
pub fn open_with_system(path: &std::path::Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let op: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_cmd: i32,
        ) -> *mut std::ffi::c_void;
    }
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    (result as isize) > 32
}

/// Abre un archivo con la aplicación predeterminada del sistema (Linux/macOS).
#[cfg(not(target_os = "windows"))]
pub fn open_with_system(path: &std::path::Path) -> bool {
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(not(target_os = "macos"))]
    let opener = "xdg-open";
    std::process::Command::new(opener)
        .arg(path)
        .spawn()
        .is_ok()
}

/// Descargas de esta sesión (de la más reciente a la más antigua).
pub fn list() -> Vec<DownloadRecord> {
    let Ok(records) = records_lock().lock() else {
        return Vec::new();
    };
    records.iter().rev().cloned().collect()
}

/// `(total, porcentaje_activo_máximo)` para el indicador nativo.
pub fn summary() -> (usize, Option<i32>) {
    let Ok(records) = records_lock().lock() else {
        return (0, None);
    };
    let active = records
        .iter()
        .filter(|r| r.state == DownloadState::InProgress)
        .map(|r| r.percent)
        .max();
    (records.len(), active)
}

pub fn indicator_text(total: usize, active_percent: Option<i32>) -> String {
    match active_percent {
        Some(p) => format!("↓ {total} · {p}%"),
        None => format!("↓ {total}"),
    }
}

pub fn tooltip_text() -> String {
    let lang = crate::i18n::active();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let records = list();
    if records.is_empty() {
        return tr("downloads.tooltip_empty").to_string();
    }
    let total = records.len();
    let active = records
        .iter()
        .filter(|r| r.state == DownloadState::InProgress)
        .count();
    let paused = records
        .iter()
        .filter(|r| r.state == DownloadState::Paused)
        .count();
    let paused_note = if paused > 0 {
        crate::i18n::tf(lang, "downloads.paused_note", &[&paused.to_string()])
    } else {
        String::new()
    };
    let last = records.first().map(|r| r.name.as_str()).unwrap_or("");
    let total_s = total.to_string();
    let active_s = active.to_string();
    let summary = crate::i18n::tf(
        lang,
        "downloads.tooltip_summary",
        &[&total_s, &active_s, &paused_note],
    );
    format!(
        "{summary}\n{}\n{}\n{}",
        crate::i18n::tf(lang, "downloads.tooltip_last", &[last]),
        crate::i18n::tf(
            lang,
            "downloads.folder_label",
            &[&download_dir().to_string_lossy()]
        ),
        tr("downloads.tooltip_click")
    )
}

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn format_bytes(bytes: i64) -> String {
    let b = bytes.max(0);
    if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{:.1} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

const PAGE_CSS: &str = r#"
.shell{max-width:920px}
.card{padding:18px 20px}
.dl-list{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px}
.dl-item{display:flex;flex-direction:column;gap:6px;padding:12px 14px;border-radius:13px;border:1px solid var(--border);background:rgba(255,255,255,.035)}
.dl-top{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}
.dl-name{font-size:13.5px;font-weight:650;color:var(--text-strong);word-break:break-all}
.dl-state{font-size:10.5px;font-weight:700;letter-spacing:.06em;text-transform:uppercase;padding:4px 9px;border-radius:999px;border:1px solid var(--border);color:var(--muted);background:rgba(255,255,255,.04)}
.dl-state.ok{color:#9ff0c6;background:rgba(126,226,168,.10);border-color:rgba(126,226,168,.28)}
.dl-state.run{color:#cfc8ff;background:rgba(124,108,255,.14);border-color:rgba(124,108,255,.34)}
.dl-state.pause{color:#ffe3a3;background:rgba(255,196,84,.12);border-color:rgba(255,196,84,.32)}
.dl-state.bad{color:#ffd0d0;background:rgba(255,139,139,.10);border-color:rgba(255,139,139,.28)}
.dl-meta{font-size:12px;color:var(--muted);word-break:break-all}
.dl-progress{height:7px;border-radius:999px;background:rgba(255,255,255,.06);overflow:hidden}
.dl-progress span{display:block;height:100%;border-radius:999px;background:linear-gradient(90deg,#7c6cff,#9fb8ff)}
.dl-actions{display:flex;gap:7px;flex-wrap:wrap;margin-top:2px}
.dl-btn{display:inline-flex;align-items:center;height:30px;padding:0 12px;border-radius:9px;font-size:11.5px;font-weight:700;text-decoration:none;color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border:1px solid rgba(var(--accent-rgb),.32);transition:background .15s,border-color .15s}
.dl-btn:hover{background:rgba(var(--accent-rgb),.16);border-color:rgba(var(--accent-rgb),.5)}
.dl-btn.ghost{color:var(--muted);background:var(--surface-2);border-color:var(--border)}
.dl-btn.ghost:hover{color:var(--text-strong)}
.dl-btn.danger{color:#ffd0d0;background:rgba(255,139,139,.08);border-color:rgba(255,139,139,.28)}
.dl-btn.danger:hover{background:rgba(255,139,139,.14);border-color:rgba(255,139,139,.45)}
.dl-tools{display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;margin-top:12px;padding-top:12px;border-top:1px solid var(--border)}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:12.5px;font-weight:600}
.note{color:var(--muted);font-size:12px;margin:0 0 14px}
"#;

/// Genera el HTML de la página de Descargas (función pura para pruebas).
pub fn render_page(records: &[DownloadRecord], dir: &str, cfg: &Config, brand_tag: &str) -> String {
    render_page_with_notice(records, dir, cfg, brand_tag, None)
}

/// Igual que `render_page` pero con un aviso opcional (p. ej. resultado de abrir o vaciar).
pub fn render_page_with_notice(
    records: &[DownloadRecord],
    dir: &str,
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(4096);
    html.push_str(&crate::page_theme::page_start_config(
        tr("downloads.title"),
        PAGE_CSS,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        escape_html(tr("downloads.eyebrow")),
        escape_html(tr("downloads.title")),
        tf(
            "downloads.subtitle",
            &[&format!("<strong>{}</strong>", escape_html(dir))]
        )
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }
    if records.is_empty() {
        html.push_str("<section class=\"card\"><div class=\"empty\"><span class=\"empty-icon\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M12 4v11\"/><path d=\"m7.5 11 4.5 4.5L16.5 11\"/><path d=\"M4.5 19.5h15\"/></svg></span><span>");
        html.push_str(&escape_html(tr("downloads.empty")));
        html.push_str("</span></div>");
        html.push_str(&format!(
            "<div class=\"dl-tools\"><span class=\"dl-meta\">{}</span><a class=\"dl-btn ghost\" href=\"{}dir\">{}</a></div></section>",
            tf("downloads.folder_label", &[&escape_html(dir)]),
            ACTION_PREFIX,
            escape_html(tr("downloads.open_dir_empty"))
        ));
    } else {
        html.push_str("<section class=\"card\"><ul class=\"dl-list\">");
        for rec in records {
            let (cls, state_label) = match rec.state {
                DownloadState::Complete => ("dl-state ok", rec.state.label_for(lang)),
                DownloadState::InProgress => ("dl-state run", rec.state.label_for(lang)),
                DownloadState::Paused => ("dl-state pause", rec.state.label_for(lang)),
                _ => ("dl-state bad", rec.state.label_for(lang)),
            };
            let bytes = if rec.total > 0 {
                format!("{} / {} · {}%", format_bytes(rec.received), format_bytes(rec.total), rec.percent)
            } else if rec.received > 0 {
                format_bytes(rec.received)
            } else {
                String::new()
            };
            html.push_str(&format!(
                "<li class=\"dl-item\"><div class=\"dl-top\"><span class=\"dl-name\">{}</span><span class=\"{}\">{}</span></div><span class=\"dl-meta\">{}<br>{}</span>",
                escape_html(&rec.name),
                cls,
                escape_html(state_label),
                escape_html(&rec.url),
                escape_html(&rec.path)
            ));
            if matches!(rec.state, DownloadState::InProgress | DownloadState::Paused) {
                html.push_str(&format!(
                    "<div class=\"dl-progress\"><span style=\"width:{}%\"></span></div>",
                    rec.percent.clamp(0, 100)
                ));
            }
            if !bytes.is_empty() {
                html.push_str(&format!("<span class=\"dl-meta\">{}</span>", escape_html(&bytes)));
            }
            match rec.state {
                DownloadState::InProgress => {
                    html.push_str(&format!(
                        "<div class=\"dl-actions\"><a class=\"dl-btn ghost\" href=\"{}pause?id={}\">{}</a><a class=\"dl-btn danger\" href=\"{}cancel?id={}\">{}</a></div>",
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(tr("downloads.pause")),
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(tr("downloads.cancel"))
                    ));
                }
                DownloadState::Paused => {
                    html.push_str(&format!(
                        "<div class=\"dl-actions\"><a class=\"dl-btn\" href=\"{}resume?id={}\">{}</a><a class=\"dl-btn danger\" href=\"{}cancel?id={}\">{}</a></div>",
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(tr("downloads.resume")),
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(tr("downloads.cancel"))
                    ));
                }
                DownloadState::Complete => {
                    let open_label = if is_pdf_path(Path::new(&rec.path)) {
                        tr("downloads.open_pdf")
                    } else {
                        tr("downloads.open")
                    };
                    html.push_str(&format!(
                        "<div class=\"dl-actions\"><a class=\"dl-btn\" href=\"{}open?id={}\">{}</a><a class=\"dl-btn ghost\" href=\"{}folder?id={}\">{}</a></div>",
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(open_label),
                        ACTION_PREFIX,
                        rec.id,
                        escape_html(tr("downloads.open_folder"))
                    ));
                }
                DownloadState::Canceled | DownloadState::Interrupted => {}
            }
            html.push_str("</li>");
        }
        html.push_str(&format!(
            "</ul><div class=\"dl-tools\"><span class=\"dl-meta\">{}</span><span class=\"dl-actions\"><a class=\"dl-btn ghost\" href=\"{}dir\">{}</a><a class=\"dl-btn ghost\" href=\"{}clear\">{}</a></span></div></section>",
            escape_html(tr("downloads.tools_note")),
            ACTION_PREFIX,
            escape_html(tr("downloads.open_folder")),
            ACTION_PREFIX,
            escape_html(tr("downloads.clear"))
        ));
    }
    html.push_str(&format!("<p class=\"note\">{}</p>", tr("downloads.note")));
    html.push_str("</main></body></html>");
    html
}

/// URL `data:` de la página de Descargas con el estado actual, tema y marca indicados.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    let dir = download_dir().to_string_lossy().into_owned();
    crate::html::data_url(&render_page(&list(), &dir, cfg, brand_tag))
}

/// URL `data:` de la página de Descargas con un aviso.
pub fn page_url_with_notice(notice: &str, cfg: &Config, brand_tag: &str) -> String {
    let dir = download_dir().to_string_lossy().into_owned();
    crate::html::data_url(&render_page_with_notice(
        &list(),
        &dir,
        cfg,
        brand_tag,
        Some(notice),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_strips_paths_controls_and_reserved_names() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename(r"C:\Users\x\..\informe final.pdf"), "informe final.pdf");
        assert_eq!(sanitize_filename("malo<>:?*|.txt"), "malo______.txt");
        assert_eq!(sanitize_filename("  .oculto.  "), "oculto");
        assert_eq!(sanitize_filename(".."), "descarga");
        assert_eq!(sanitize_filename(""), "descarga");
        assert_eq!(sanitize_filename("CON.txt"), "_CON.txt");
        assert_eq!(sanitize_filename("a\nb\tc.txt"), "abc.txt");
        let long = format!("{}.txt", "x".repeat(200));
        let clean = sanitize_filename(&long);
        assert!(clean.chars().count() <= 120);
        assert!(clean.ends_with(".txt"));
    }

    #[test]
    fn unique_path_adds_counter_without_overwriting() {
        let dir = Path::new("/tmp/jupiter-test-dl");
        let mut taken = HashSet::new();
        let exists_none = |_: &Path| false;
        let p0 = unique_path_with(dir, "../informe.txt", &taken, exists_none);
        assert_eq!(p0, dir.join("informe.txt"));
        taken.insert(p0.clone());
        let p1 = unique_path_with(dir, "informe.txt", &taken, exists_none);
        assert_eq!(p1, dir.join("informe (1).txt"));
        taken.insert(p1.clone());
        let p2 = unique_path_with(dir, "informe.txt", &taken, exists_none);
        assert_eq!(p2, dir.join("informe (2).txt"));
        let existing = |p: &Path| p == dir.join("sin-puntos");
        assert_eq!(unique_path_with(dir, "sin-puntos", &HashSet::new(), existing), dir.join("sin-puntos (1)"));
    }

    #[test]
    fn indicator_and_page_render_escape_dynamic_data() {
        assert_eq!(indicator_text(0, None), "↓ 0");
        assert_eq!(indicator_text(2, None), "↓ 2");
        assert_eq!(indicator_text(2, Some(42)), "↓ 2 · 42%");
        let rec = DownloadRecord {
            id: 1,
            name: "a<b>.txt".to_string(),
            url: "https://e.test/?a=1&b=2".to_string(),
            path: "/home/x/Downloads/a<b>.txt".to_string(),
            received: 50,
            total: 100,
            percent: 50,
            state: DownloadState::Complete,
        };
        let html = render_page(&[rec], "/tmp/Descargas", &Config::default(), "Rust · CEF");
        assert!(html.contains("a&lt;b&gt;.txt"));
        assert!(html.contains("https://e.test/?a=1&amp;b=2"));
        assert!(html.contains("Completada"));
        assert!(html.contains("/tmp/Descargas"));
        assert!(!html.contains("a<b>.txt"));
        let empty = render_page(&[], "/tmp/Descargas", &Config::default(), "Rust · CEF");
        assert!(empty.contains("Aún no hay descargas"));
    }

    #[test]
    fn render_uses_config_theme_and_brand_tag() {
        let cfg = Config {
            accent: "blue".to_string(),
            page_theme: "sunset".to_string(),
            ..Config::default()
        };
        let html = render_page(&[], "/tmp/Descargas", &cfg, "Servo");
        assert!(html.contains("--accent:#3f8cff"));
        assert!(html.contains("--bg:#17100e"));
        assert!(html.contains("<span class=\"tag\">Servo</span>"));
        assert!(!html.contains("Rust · CEF"));
    }

    #[test]
    fn parse_action_reads_open_folder_dir_and_clear() {
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/open?id=7"),
            Some(DownloadAction::Open(7))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/folder?id=12"),
            Some(DownloadAction::OpenFolder(12))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/dir"),
            Some(DownloadAction::OpenDir)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/clear"),
            Some(DownloadAction::Clear)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/pause?id=7"),
            Some(DownloadAction::Pause(7))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/resume?id=7"),
            Some(DownloadAction::Resume(7))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/cancel?id=12"),
            Some(DownloadAction::Cancel(12))
        );
        assert_eq!(parse_action("https://jupiter.invalid/downloads/pause"), None);
        assert_eq!(parse_action("https://jupiter.invalid/downloads/pause?id=x"), None);
        assert_eq!(parse_action("https://jupiter.invalid/downloads/cancel?x=1"), None);
        assert_eq!(
            parse_action("https://jupiter.invalid/downloads/open?id=7&x=1"),
            Some(DownloadAction::Open(7))
        );
        assert_eq!(parse_action("https://jupiter.invalid/downloads/open?id=x"), None);
        assert_eq!(parse_action("https://jupiter.invalid/downloads/open"), None);
        assert_eq!(parse_action("https://jupiter.invalid/downloads/other?id=1"), None);
        assert_eq!(parse_action("https://jupiter.invalid/downloads/clear?x=1"), None);
        assert_eq!(parse_action("https://example.com/downloads/clear"), None);
        assert!(is_page_action("https://jupiter.invalid/downloads"));
        assert!(is_page_action("https://jupiter.invalid/downloads?x=1"));
        assert!(is_page_action("https://jupiter.invalid/downloads#lista"));
        assert!(!is_page_action("https://jupiter.invalid/downloads/clear"));
        assert!(!is_page_action("https://jupiter.invalid/downloads/open?id=1"));
        assert!(!is_page_action("https://jupiter.invalid/downloadsx"));
        assert!(!is_page_action("https://example.com/downloads"));
    }

    #[test]
    fn is_pdf_path_checks_extension_case_insensitively() {
        assert!(is_pdf_path(Path::new("/a/Informe.PDF")));
        assert!(is_pdf_path(Path::new("C:\\x\\doc.pdf")));
        assert!(!is_pdf_path(Path::new("/a/doc.pdf.txt")));
        assert!(!is_pdf_path(Path::new("/a/pdf")));
        assert!(!is_pdf_path(Path::new("")));
    }

    #[test]
    fn page_shows_open_buttons_for_completed_and_escapes_notice() {
        let done_pdf = DownloadRecord {
            id: 3,
            name: "informe.pdf".to_string(),
            url: "https://e.test/informe.pdf".to_string(),
            path: "/tmp/Descargas/informe.pdf".to_string(),
            received: 10,
            total: 10,
            percent: 100,
            state: DownloadState::Complete,
        };
        let running = DownloadRecord {
            id: 4,
            name: "video.mp4".to_string(),
            url: "https://e.test/video.mp4".to_string(),
            path: "/tmp/Descargas/video.mp4".to_string(),
            received: 5,
            total: 100,
            percent: 5,
            state: DownloadState::InProgress,
        };
        let paused = DownloadRecord {
            id: 5,
            name: "grande.zip".to_string(),
            url: "https://e.test/grande.zip".to_string(),
            path: "/tmp/Descargas/grande.zip".to_string(),
            received: 42,
            total: 100,
            percent: 42,
            state: DownloadState::Paused,
        };
        let html = render_page_with_notice(
            &[done_pdf, running, paused],
            "/tmp/Descargas",
            &Config::default(),
            "CEF",
            Some("Aviso <raro> & 1"),
        );
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/open?id=3\">Abrir PDF</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/folder?id=3\">Abrir carpeta</a>"));
        assert!(!html.contains("https://jupiter.invalid/downloads/open?id=4"));
        assert!(!html.contains("https://jupiter.invalid/downloads/folder?id=4"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/pause?id=4\">Pausar</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/cancel?id=4\">Cancelar</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/resume?id=5\">Reanudar</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/cancel?id=5\">Cancelar</a>"));
        assert!(html.contains("dl-state pause\">Pausada</span>"));
        assert!(!html.contains("pause?id=3"));
        assert!(!html.contains("cancel?id=3"));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/dir\""));
        assert!(html.contains("href=\"https://jupiter.invalid/downloads/clear\""));
        assert!(html.contains("Aviso &lt;raro&gt; &amp; 1"));
        assert!(!html.contains("Aviso <raro>"));

        let empty = render_page(&[], "/tmp/Descargas", &Config::default(), "CEF");
        assert!(empty.contains("href=\"https://jupiter.invalid/downloads/dir\""));
        assert!(!empty.contains("https://jupiter.invalid/downloads/clear"));
    }

    #[test]
    fn update_and_local_transitions_pause_resume_and_cancel() {
        let id = 9_999_991;
        update_download(id, "https://e.test/a.bin", "a.bin", 10, 100, 10, false, false, false, true);
        let rec = list().into_iter().find(|r| r.id == id).expect("registro");
        assert_eq!(rec.state, DownloadState::Paused);
        assert_eq!(download_name(id).as_deref(), Some("a.bin"));
        assert_eq!(split_name("a.bin"), ("a".into(), ".bin".into()));

        assert_eq!(mark_paused(id, false).as_deref(), Some("a.bin"));
        let rec = list().into_iter().find(|r| r.id == id).expect("registro");
        assert_eq!(rec.state, DownloadState::InProgress);

        assert_eq!(mark_paused(id, true).as_deref(), Some("a.bin"));
        assert_eq!(mark_canceled(id).as_deref(), Some("a.bin"));
        let rec = list().into_iter().find(|r| r.id == id).expect("registro");
        assert_eq!(rec.state, DownloadState::Canceled);

        // Una descarga ya cancelada no se puede pausar ni cancelar otra vez.
        assert_eq!(mark_paused(id, true), None);
        assert_eq!(mark_canceled(id), None);
        assert_eq!(download_name(id + 1), None);
        clear_records();
    }
}
