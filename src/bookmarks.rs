//! Fachada CEF de los marcadores compartidos en `jupiter-core`.
//!
//! La persistencia, consulta, importación y render viven en `jupiter_core::bookmarks`; aquí
//! solo se inyectan la configuración activa y la marca CEF en la URL `data:` y se abre el
//! diálogo nativo de archivo para importar marcadores HTML.

use cef::*;

pub use jupiter_core::bookmarks::{all, contains, import_file, is_import_action, toggle, update_title};

/// URL `data:` de la página interna de marcadores con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::bookmarks::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

/// URL `data:` de la página de marcadores con un aviso (resultado de importar).
pub fn page_url_with_notice(notice: &str) -> String {
    jupiter_core::bookmarks::page_url_with_notice(
        notice,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

wrap_run_file_dialog_callback! {
    struct BookmarkImportDialog {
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
            let notice = match import_file(std::path::Path::new(&path)) {
                Ok((0, 0)) => "El archivo no contenía marcadores web (http/https).".to_string(),
                Ok((added, skipped)) => format!(
                    "Importados {added} marcadores nuevos · {skipped} omitidos (duplicados o no válidos)."
                ),
                Err(err) => format!("No se pudo importar: {err}"),
            };
            crate::engine::backend().navigate(self.tab_id, &page_url_with_notice(&notice));
        }
    }
}

/// Abre el diálogo nativo de archivo para importar marcadores HTML en la pestaña `tab_id`.
pub fn prompt_import(browser: &mut Browser, tab_id: u32) {
    let Some(host) = browser.host() else {
        return;
    };
    let lang = crate::page_theme::current_config().lang();
    let title = CefString::from(jupiter_core::i18n::t(lang, "bookmarks.dialog_title"));
    let mut filters = CefStringList::new();
    filters.append(jupiter_core::i18n::t(lang, "bookmarks.filter_html"));
    filters.append("*.html;*.htm");
    filters.append(jupiter_core::i18n::t(lang, "bookmarks.filter_all"));
    filters.append("*.*");
    let mut callback = BookmarkImportDialog::new(tab_id);
    host.run_file_dialog(
        FileDialogMode::OPEN,
        Some(&title),
        None,
        Some(&mut filters),
        Some(&mut callback),
    );
}
