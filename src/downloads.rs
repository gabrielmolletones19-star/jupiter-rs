//! Fachada CEF de las descargas nativas compartidas en `jupiter-core`.
//!
//! El estado, la sanitización de nombres, el registro de descargas y el render de la
//! página interna viven en `jupiter_core::downloads`; aquí solo se inyectan la
//! configuración activa y la marca CEF en la URL `data:`, y se ejecutan las acciones de la
//! página (abrir archivo o PDF con el visor del sistema, abrir carpeta y vaciar la lista).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use cef::{DownloadItemCallback, ImplDownloadItemCallback};

pub use jupiter_core::downloads::{begin_download, indicator_text, summary, tooltip_text, update_download};
use jupiter_core::downloads::{
    DownloadAction, clear_records, completed_path, download_dir, download_name, is_page_action,
    is_pdf_path, mark_canceled, mark_paused, open_with_system, page_url_with_notice, parse_action,
};

// Callbacks de control de CEF (pausar/reanudar/cancelar) de las descargas en curso.
// `DownloadItemCallback` es un objeto CEF de refcount y no es Send/Sync; tanto
// `on_download_updated` como `on_before_browse` (donde se atienden las acciones de la página
// Descargas) corren en el hilo UI de CEF, así que se guardan en un thread-local.
thread_local! {
    static CONTROLS: RefCell<HashMap<u32, DownloadItemCallback>> = RefCell::new(HashMap::new());
}

/// Guarda el callback de control de CEF para una descarga en curso (hilo UI).
pub fn register_download_control(id: u32, callback: &DownloadItemCallback) {
    CONTROLS.with(|controls| {
        controls.borrow_mut().insert(id, callback.clone());
    });
}

/// Suelta el callback de una descarga que ya terminó o se canceló.
pub fn unregister_download_control(id: u32) {
    CONTROLS.with(|controls| {
        controls.borrow_mut().remove(&id);
    });
}

/// Ejecuta pausar/reanudar/cancelar sobre el callback CEF de una descarga. Devuelve
/// `false` si la descarga ya no tiene callback vivo (terminó, se canceló o el navegador
/// no está en el hilo UI).
fn call_control(id: u32, action: DownloadAction) -> bool {
    CONTROLS.with(|controls| {
        let mut map = controls.borrow_mut();
        let Some(cb) = map.get(&id) else {
            return false;
        };
        match action {
            DownloadAction::Pause(_) => cb.pause(),
            DownloadAction::Resume(_) => cb.resume(),
            DownloadAction::Cancel(_) => cb.cancel(),
            _ => return false,
        }
        if matches!(action, DownloadAction::Cancel(_)) {
            map.remove(&id);
        }
        true
    })
}

/// `true` si la URL es una acción de la página de Descargas.
pub fn is_action(url: &str) -> bool {
    parse_action(url).is_some()
}

/// `true` si la URL es la página de Descargas (`https://jupiter.invalid/downloads`).
pub fn is_open_url(url: &str) -> bool {
    is_page_action(url)
}

/// Ejecuta una acción de la página de Descargas y devuelve la URL `data:` siguiente con el
/// aviso de resultado. Devuelve `None` si la URL no es una acción reconocida.
pub fn handle_action(url: &str) -> Option<String> {
    let action = parse_action(url)?;
    let cfg = crate::page_theme::current_config();
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| jupiter_core::i18n::tf(lang, key, args);
    let notice = match action {
        DownloadAction::Clear => {
            let n = clear_records();
            if n == 0 {
                tr("downloads.clear_empty").to_string()
            } else if n == 1 {
                tr("downloads.cleared_one").to_string()
            } else {
                tf("downloads.cleared_many", &[&n.to_string()])
            }
        }
        DownloadAction::Open(id) => open_notice(id, lang),
        DownloadAction::OpenFolder(id) => open_folder_notice(id, lang),
        DownloadAction::Pause(id) => pause_notice(id, true, lang),
        DownloadAction::Resume(id) => pause_notice(id, false, lang),
        DownloadAction::Cancel(id) => cancel_notice(id, lang),
        DownloadAction::OpenDir => {
            let dir = download_dir();
            let _ = std::fs::create_dir_all(&dir);
            if open_with_system(&dir) {
                tf(
                    "downloads.opening_downloads_folder",
                    &[&dir.to_string_lossy()],
                )
            } else {
                tf("downloads.open_folder_failed", &[&dir.to_string_lossy()])
            }
        }
    };
    Some(page_url_with_notice(
        &notice,
        &cfg,
        crate::page_theme::BRAND_TAG,
    ))
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn open_notice(id: u32, lang: jupiter_core::i18n::Lang) -> String {
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| jupiter_core::i18n::tf(lang, key, args);
    let Some(path) = completed_path(id) else {
        return tr("downloads.open_not_done").to_string();
    };
    if !path.is_file() {
        return tf("downloads.file_missing", &[&path.to_string_lossy()]);
    }
    let name = file_name_of(&path);
    if open_with_system(&path) {
        if is_pdf_path(&path) {
            tf("downloads.opening_pdf", &[&name])
        } else {
            tf("downloads.opening_app", &[&name])
        }
    } else {
        tf("downloads.open_failed", &[&name])
    }
}

fn pause_notice(id: u32, pause: bool, lang: jupiter_core::i18n::Lang) -> String {
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| jupiter_core::i18n::tf(lang, key, args);
    let Some(name) = download_name(id) else {
        return tr("downloads.not_in_list").to_string();
    };
    let action = if pause {
        DownloadAction::Pause(id)
    } else {
        DownloadAction::Resume(id)
    };
    if !call_control(id, action) {
        return if pause {
            tf("downloads.pause_failed", &[&name])
        } else {
            tf("downloads.resume_failed", &[&name])
        };
    }
    if mark_paused(id, pause).is_none() {
        return tf("downloads.no_longer_in_progress", &[&name]);
    }
    if pause {
        tf("downloads.paused_ok", &[&name])
    } else {
        tf("downloads.resumed_ok", &[&name])
    }
}

fn cancel_notice(id: u32, lang: jupiter_core::i18n::Lang) -> String {
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| jupiter_core::i18n::tf(lang, key, args);
    let Some(name) = download_name(id) else {
        return tr("downloads.not_in_list").to_string();
    };
    if !call_control(id, DownloadAction::Cancel(id)) {
        return tf("downloads.cancel_failed", &[&name]);
    }
    let _ = mark_canceled(id);
    tf("downloads.canceled_ok", &[&name])
}

fn open_folder_notice(id: u32, lang: jupiter_core::i18n::Lang) -> String {
    let tr = |key: &'static str| -> &'static str { jupiter_core::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| jupiter_core::i18n::tf(lang, key, args);
    let Some(path) = completed_path(id) else {
        return tr("downloads.open_not_done").to_string();
    };
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| path.clone());
    if open_with_system(&dir) {
        tf("downloads.opening_folder", &[&dir.to_string_lossy()])
    } else {
        tf("downloads.open_folder_failed", &[&dir.to_string_lossy()])
    }
}

/// URL `data:` de la página interna de descargas con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::downloads::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
