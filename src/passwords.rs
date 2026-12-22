//! Fachada CEF de la bóveda local de contraseñas compartida en `jupiter-core`.
//!
//! El cifrado (PBKDF2-HMAC-SHA256 + AES-256-GCM), la persistencia en `vault.bin`, el CSV y el
//! render de la página viven en `jupiter_core::passwords`; aquí se inyectan el tema y la marca
//! CEF, se aplican las acciones `https://jupiter.invalid/passwords?...` y se abre el diálogo
//! nativo para importar un CSV.

use cef::*;
use jupiter_core::passwords::{ACTION_BASE, apply_action, is_import_action};

/// URL `data:` de la página de contraseñas con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::passwords::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

/// URL `data:` de la página de contraseñas con un aviso (resultado de una acción/importación).
pub fn page_url_with_notice(notice: &str) -> String {
    jupiter_core::passwords::page_url_with_notice(
        notice,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

/// Aplica una URL de la página de contraseñas (`ACTION_BASE` o `ACTION_BASE?accion`).
/// Devuelve la página a la que navegar, o `None` si la URL no es nuestra.
pub fn handle_action(url: &str) -> Option<String> {
    let rest = url.strip_prefix(ACTION_BASE)?;
    if rest.is_empty() {
        return Some(page_url());
    }
    let query = rest.strip_prefix('?')?;
    match apply_action(query) {
        Some(notice) => Some(page_url_with_notice(&notice)),
        None => Some(page_url()),
    }
}

/// `true` si la URL es la acción interna de importar contraseñas desde CSV.
pub fn is_import(url: &str) -> bool {
    is_import_action(url)
}

wrap_run_file_dialog_callback! {
    struct PasswordImportDialog {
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
            let lang = crate::page_theme::current_config().lang();
            let notice = match jupiter_core::passwords::import_csv_file_lang(
                std::path::Path::new(&path),
                lang,
            ) {
                Ok((added, skipped)) => jupiter_core::i18n::tf(
                    lang,
                    "passwords.imported",
                    &[&added.to_string(), &skipped.to_string()],
                ),
                Err(err) => jupiter_core::i18n::tf(lang, "passwords.import_failed", &[&err]),
            };
            crate::engine::backend().navigate(self.tab_id, &page_url_with_notice(&notice));
        }
    }
}

/// Abre el diálogo nativo de archivo para importar un CSV de contraseñas en la pestaña `tab_id`.
pub fn prompt_import(browser: &mut Browser, tab_id: u32) {
    let Some(host) = browser.host() else {
        return;
    };
    let lang = crate::page_theme::current_config().lang();
    let title = CefString::from(jupiter_core::i18n::t(lang, "passwords.dialog_title"));
    let mut filters = CefStringList::new();
    filters.append(jupiter_core::i18n::t(lang, "passwords.filter_csv"));
    filters.append("*.csv");
    filters.append(jupiter_core::i18n::t(lang, "passwords.filter_all"));
    filters.append("*.*");
    let mut callback = PasswordImportDialog::new(tab_id);
    host.run_file_dialog(
        FileDialogMode::OPEN,
        Some(&title),
        None,
        Some(&mut filters),
        Some(&mut callback),
    );
}
