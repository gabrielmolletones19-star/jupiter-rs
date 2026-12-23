//! Fachada CEF de la página interna de Ajustes compartida en `jupiter-core`.
//!
//! El HTML/CSS, la lectura de `https://jupiter.invalid/set?...` y la aplicación de
//! opciones (`apply_query_to`) viven en `jupiter_core::settings`; aquí se inyectan la
//! configuración activa y la marca CEF, se aplica la acción al estado global del binario y
//! se abren los diálogos nativos para exportar/importar `config.txt`.

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use cef::*;
use jupiter_core::config::{self, Config};
use jupiter_core::settings::{
    ACTION_PREFIX, EXPORT_URL, IMPORT_URL, apply_query_to, normalize_section, page_url_with_section,
    read_import_file, write_export_file,
};

/// Última sección de Ajustes mostrada (barra lateral). Las acciones de la página añaden
/// `#view=<sección>` al enlace y aquí se recuerda para recargar en la misma sección.
static LAST_VIEW: OnceLock<Mutex<String>> = OnceLock::new();

fn last_view() -> String {
    LAST_VIEW
        .get_or_init(|| Mutex::new("inicio".to_string()))
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_else(|_| "inicio".to_string())
}

fn remember_view(section: &'static str) {
    if let Ok(mut guard) = LAST_VIEW
        .get_or_init(|| Mutex::new("inicio".to_string()))
        .lock()
    {
        *guard = section.to_string();
    }
}

/// URL `data:` de la página de ajustes con el tema y la marca CEF activos.
pub fn page_url() -> String {
    page_url_with_section(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
        None,
        &last_view(),
    )
}

/// URL `data:` de la página de ajustes con un aviso de resultado.
pub fn page_url_with_notice(notice: &str) -> String {
    page_url_with_section(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
        Some(notice),
        &last_view(),
    )
}

/// Aplica `cfg` al estado global, guarda `config.txt` y refresca la barra/tema.
fn apply_config(cfg: Config) {
    jupiter_core::i18n::set_active(cfg.lang());
    {
        let mut st = crate::state::state().lock().unwrap();
        st.config = cfg.clone();
        st.shields.set_enabled(cfg.shields_enabled);
        st.shields.set_allowlist(&cfg.shields_allowlist);
        st.shields.set_page_filters(cfg.cosmetic_filters, cfg.scriptlets, cfg.cookie_notices);
    }
    let _ = config::save(&cfg);
    crate::native_ui::refresh_language();
    crate::native_ui::refresh_all();
    crate::native_ui::apply_window_theme();
}

/// Aplica una acción `https://jupiter.invalid/set?...`. Devuelve `true` si era nuestra.
pub fn handle_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(ACTION_PREFIX) else {
        return false;
    };
    let (query, view) = match rest.split_once('#') {
        Some((query, fragment)) => {
            let section = fragment
                .strip_prefix("view=")
                .and_then(normalize_section);
            (query, section)
        }
        None => (rest, None),
    };
    if let Some(section) = view {
        remember_view(section);
    }
    let mut cfg = crate::page_theme::current_config();
    if apply_query_to(&mut cfg, query) {
        apply_config(cfg);
    }
    true
}

/// `true` si la URL pide exportar los ajustes a un archivo.
pub fn is_export_action(url: &str) -> bool {
    url.strip_prefix(EXPORT_URL)
        .map(|rest| rest.is_empty() || rest.starts_with('?') || rest.starts_with('#'))
        .unwrap_or(false)
}

/// `true` si la URL pide importar ajustes desde un archivo.
pub fn is_import_action(url: &str) -> bool {
    url.strip_prefix(IMPORT_URL)
        .map(|rest| rest.is_empty() || rest.starts_with('?') || rest.starts_with('#'))
        .unwrap_or(false)
}

fn export_notice(path: &Path) -> String {
    let cfg = crate::page_theme::current_config();
    let lang = cfg.lang();
    match write_export_file(path, &cfg) {
        Ok(()) => jupiter_core::i18n::tf(lang, "settings.exported", &[&path.display().to_string()]),
        Err(err) => format!("{err}."),
    }
}

fn import_notice(path: &Path) -> String {
    match read_import_file(path) {
        Ok(cfg) => {
            apply_config(cfg);
            let lang = crate::page_theme::current_config().lang();
            jupiter_core::i18n::tf(lang, "settings.imported", &[&path.display().to_string()])
        }
        Err(err) => {
            let lang = crate::page_theme::current_config().lang();
            jupiter_core::i18n::tf(lang, "settings.import_failed", &[&err])
        }
    }
}

wrap_run_file_dialog_callback! {
    struct SettingsExportDialog {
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
            let notice = export_notice(Path::new(&path));
            crate::engine::backend().navigate(self.tab_id, &page_url_with_notice(&notice));
        }
    }
}

wrap_run_file_dialog_callback! {
    struct SettingsImportDialog {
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
            let notice = import_notice(Path::new(&path));
            crate::engine::backend().navigate(self.tab_id, &page_url_with_notice(&notice));
        }
    }
}

fn config_filters(lang: jupiter_core::i18n::Lang) -> CefStringList {
    let mut filters = CefStringList::new();
    filters.append(jupiter_core::i18n::t(lang, "settings.filter_config"));
    filters.append("*.txt");
    filters.append(jupiter_core::i18n::t(lang, "settings.filter_all"));
    filters.append("*.*");
    filters
}

/// Abre el diálogo nativo «Guardar como» para exportar `config.txt` en la pestaña `tab_id`.
pub fn prompt_export(browser: &mut Browser, tab_id: u32) {
    let Some(host) = browser.host() else {
        return;
    };
    let lang = crate::page_theme::current_config().lang();
    let title = CefString::from(jupiter_core::i18n::t(lang, "settings.export_dialog_title"));
    // Ruta por defecto en Descargas (carpeta conocida por el diálogo nativo).
    let default_path = jupiter_core::downloads::download_dir().join("jupiter-config.txt");
    let default_text = default_path.to_string_lossy().into_owned();
    let default_name = CefString::from(default_text.as_str());
    let mut filters = config_filters(lang);
    let mut callback = SettingsExportDialog::new(tab_id);
    host.run_file_dialog(
        FileDialogMode::SAVE,
        Some(&title),
        Some(&default_name),
        Some(&mut filters),
        Some(&mut callback),
    );
}

/// Abre el diálogo nativo de archivo para importar un `config.txt` en la pestaña `tab_id`.
pub fn prompt_import(browser: &mut Browser, tab_id: u32) {
    let Some(host) = browser.host() else {
        return;
    };
    let lang = crate::page_theme::current_config().lang();
    let title = CefString::from(jupiter_core::i18n::t(lang, "settings.import_dialog_title"));
    let mut filters = config_filters(lang);
    let mut callback = SettingsImportDialog::new(tab_id);
    host.run_file_dialog(
        FileDialogMode::OPEN,
        Some(&title),
        None,
        Some(&mut filters),
        Some(&mut callback),
    );
}
