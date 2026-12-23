//! Fachada CEF del historial compartido en `jupiter-core`.
//!
//! La persistencia, consulta, render e importación desde otros navegadores (SQLite en
//! `jupiter_core::history_import`) viven en el núcleo; aquí se inyectan la configuración activa
//! y la marca CEF, se resuelven las acciones `https://jupiter.invalid/history/import?...` y se
//! abre el diálogo nativo para elegir una base de historial.

use cef::*;

pub use jupiter_core::history::{recent, record, update_title};
pub use jupiter_core::history_import::{is_file_import, is_import_action};

/// `true` si la URL abre la página del historial (`https://jupiter.invalid/history`).
pub fn handle_action(url: &str) -> bool {
    jupiter_core::history::is_page_action(url)
}

/// URL `data:` de la página interna del historial con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::history::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

/// URL `data:` del historial con un aviso (resultado de importar).
pub fn page_url_with_notice(notice: &str) -> String {
    jupiter_core::history::page_url_with_notice(
        notice,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

fn notice_for(label: Option<&str>, result: Result<(usize, usize), String>) -> String {
    match result {
        Ok((added, existing)) => match label {
            Some(label) => format!(
                "Historial de {label}: {added} visitas nuevas importadas · {existing} ya estaban en Jupiter."
            ),
            None => format!(
                "Historial importado: {added} visitas nuevas · {existing} ya estaban en Jupiter."
            ),
        },
        Err(err) => format!("No se pudo importar: {err}."),
    }
}

/// Procesa una acción `https://jupiter.invalid/history/import?browser=…` y devuelve el aviso.
pub fn import_notice_from_url(url: &str) -> String {
    let Some(browser) = jupiter_core::history_import::browser_from_url(url) else {
        return "Acción de importación no reconocida.".to_string();
    };
    notice_for(
        Some(browser.label()),
        jupiter_core::history_import::import_from_browser(browser),
    )
}

wrap_run_file_dialog_callback! {
    struct HistoryImportDialog {
        tab_id: u32,
    }
    impl RunFileDialogCallback {
        fn on_file_dialog_dismissed(&self, file_paths: Option<&mut CefStringList>) {
            let paths: Vec<String> = file_paths
                .map(|list| (*list).clone().into_iter().collect())
                .unwrap_or_default();
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let notice = notice_for(
                None,
                jupiter_core::history_import::import_from_path(std::path::Path::new(&path)),
            );
            crate::engine::backend().navigate(self.tab_id, &page_url_with_notice(&notice));
        }
    }
}

/// Abre el diálogo nativo de archivo para importar una base de historial en la pestaña `tab_id`.
pub fn prompt_import(browser: &mut Browser, tab_id: u32) {
    let Some(host) = browser.host() else {
        return;
    };
    let lang = crate::page_theme::current_config().lang();
    let title = CefString::from(jupiter_core::i18n::t(lang, "history.dialog_title"));
    let mut filters = CefStringList::new();
    filters.append(jupiter_core::i18n::t(lang, "history.filter_db"));
    filters.append("History;places.sqlite;*.sqlite;*.db");
    filters.append(jupiter_core::i18n::t(lang, "history.filter_all"));
    filters.append("*.*");
    let mut callback = HistoryImportDialog::new(tab_id);
    host.run_file_dialog(
        FileDialogMode::OPEN,
        Some(&title),
        None,
        Some(&mut filters),
        Some(&mut callback),
    );
}
