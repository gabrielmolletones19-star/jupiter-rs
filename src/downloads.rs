//! Fachada CEF de las descargas nativas compartidas en `jupiter-core`.
//!
//! El estado, la sanitización de nombres, el registro de descargas y el render de la
//! página interna viven en `jupiter_core::downloads`; aquí solo se inyectan la
//! configuración activa y la marca CEF en la URL `data:`, y se ejecutan las acciones de la
//! página (abrir archivo o PDF con el visor del sistema, abrir carpeta y vaciar la lista).

use std::path::Path;

pub use jupiter_core::downloads::{begin_download, indicator_text, summary, tooltip_text, update_download};
use jupiter_core::downloads::{
    DownloadAction, clear_records, completed_path, download_dir, is_page_action, is_pdf_path,
    open_with_system, page_url_with_notice, parse_action,
};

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
