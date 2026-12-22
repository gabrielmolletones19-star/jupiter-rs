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
    let notice = match action {
        DownloadAction::Clear => {
            let n = clear_records();
            if n == 0 {
                "La lista de descargas ya estaba vacía.".to_string()
            } else if n == 1 {
                "Lista vaciada: 1 registro quitado de esta sesión (el archivo sigue en disco)."
                    .to_string()
            } else {
                format!(
                    "Lista vaciada: {n} registros quitados de esta sesión (los archivos siguen en disco)."
                )
            }
        }
        DownloadAction::Open(id) => open_notice(id),
        DownloadAction::OpenFolder(id) => open_folder_notice(id),
        DownloadAction::Pause(id) => pause_notice(id, true),
        DownloadAction::Resume(id) => pause_notice(id, false),
        DownloadAction::Cancel(id) => cancel_notice(id),
        DownloadAction::OpenDir => {
            let dir = download_dir();
            let _ = std::fs::create_dir_all(&dir);
            if open_with_system(&dir) {
                format!("Abriendo carpeta de descargas: {}", dir.display())
            } else {
                format!("No se pudo abrir la carpeta: {}", dir.display())
            }
        }
    };
    Some(page_url_with_notice(
        &notice,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    ))
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn open_notice(id: u32) -> String {
    let Some(path) = completed_path(id) else {
        return "La descarga no está completada o ya no está en la lista.".to_string();
    };
    if !path.is_file() {
        return format!("El archivo ya no existe en disco: {}", path.display());
    }
    let name = file_name_of(&path);
    if open_with_system(&path) {
        if is_pdf_path(&path) {
            format!("Abriendo PDF con el visor del sistema: {name}")
        } else {
            format!("Abriendo con la aplicación del sistema: {name}")
        }
    } else {
        format!("No se pudo abrir con el sistema: {name}")
    }
}

fn pause_notice(id: u32, pause: bool) -> String {
    let Some(name) = download_name(id) else {
        return "La descarga ya no está en la lista.".to_string();
    };
    let action = if pause {
        DownloadAction::Pause(id)
    } else {
        DownloadAction::Resume(id)
    };
    if !call_control(id, action) {
        return if pause {
            format!("No se pudo pausar «{name}»: la descarga ya no está en curso.")
        } else {
            format!("No se pudo reanudar «{name}»: la descarga ya no está en curso.")
        };
    }
    if mark_paused(id, pause).is_none() {
        return format!("«{name}» ya no está en curso.");
    }
    if pause {
        format!("Descarga pausada: {name}")
    } else {
        format!("Descarga reanudada: {name}")
    }
}

fn cancel_notice(id: u32) -> String {
    let Some(name) = download_name(id) else {
        return "La descarga ya no está en la lista.".to_string();
    };
    if !call_control(id, DownloadAction::Cancel(id)) {
        return format!("No se pudo cancelar «{name}»: la descarga ya no está en curso.");
    }
    let _ = mark_canceled(id);
    format!("Descarga cancelada: {name}")
}

fn open_folder_notice(id: u32) -> String {
    let Some(path) = completed_path(id) else {
        return "La descarga no está completada o ya no está en la lista.".to_string();
    };
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| path.clone());
    if open_with_system(&dir) {
        format!("Abriendo carpeta: {}", dir.display())
    } else {
        format!("No se pudo abrir la carpeta: {}", dir.display())
    }
}

/// URL `data:` de la página interna de descargas con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::downloads::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
