//! Fachada CEF de la página interna de Privacidad compartida en `jupiter-core`.
//!
//! El HTML, el parseo de acciones y la limpieza diferida de la caché de disco viven en
//! `jupiter_core::privacy`; aquí se ejecutan las acciones sobre el perfil activo: borrar el
//! historial (`history::clear`), la lista de descargas (`downloads::clear_records`), las
//! cookies (gestor global de CEF) y la caché HTTP (`RequestContext::clear_http_cache` más el
//! marcador de limpieza al arrancar).

use cef::*;
use jupiter_core::privacy::{self, ClearKind};

wrap_delete_cookies_callback! {
    struct CookiesDeleted;
    impl DeleteCookiesCallback {
        fn on_complete(&self, _num_deleted: i32) {}
    }
}

wrap_completion_callback! {
    struct CacheCleared;
    impl CompletionCallback {
        fn on_complete(&self) {}
    }
}

/// `true` si la URL es la página de privacidad o una de sus acciones de borrado.
pub fn is_page_action(url: &str) -> bool {
    privacy::is_page_action(url)
}

/// URL `data:` de la página de Privacidad con el tema y la marca CEF activos.
pub fn page_url() -> String {
    privacy::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
        None,
    )
}

/// URL `data:` de la página de Privacidad con un aviso de resultado.
pub fn page_url_with_notice(notice: &str) -> String {
    privacy::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
        Some(notice),
    )
}

/// Procesa una URL de la página de privacidad y devuelve la siguiente URL `data:`.
/// Devuelve `None` si la URL no es nuestra. Las acciones de borrado se ejecutan en el hilo
/// UI de CEF (donde corre `RequestHandler::on_before_browse`).
pub fn handle_action(url: &str) -> Option<String> {
    if !privacy::is_page_action(url) {
        return None;
    }
    let Some(kind) = privacy::clear_kind_from_url(url) else {
        return Some(page_url());
    };
    let lang = crate::page_theme::current_config().lang();
    Some(page_url_with_notice(&clear(kind, lang)))
}

fn clear_history_part(lang: jupiter_core::i18n::Lang) -> String {
    let n = jupiter_core::history::clear();
    let key = if n == 1 {
        "privacy.clear_history_one"
    } else {
        "privacy.clear_history_many"
    };
    jupiter_core::i18n::tf(lang, key, &[&n.to_string()])
}

fn clear_downloads_part(lang: jupiter_core::i18n::Lang) -> String {
    let n = jupiter_core::downloads::clear_records();
    let key = if n == 1 {
        "privacy.clear_downloads_one"
    } else {
        "privacy.clear_downloads_many"
    };
    jupiter_core::i18n::tf(lang, key, &[&n.to_string()])
}

fn clear_cookies_part(lang: jupiter_core::i18n::Lang) -> String {
    let Some(manager) = cookie_manager_get_global_manager(None) else {
        return jupiter_core::i18n::t(lang, "privacy.clear_cookies_manager_fail").to_string();
    };
    let empty = CefString::from("");
    let mut callback = CookiesDeleted::new();
    // URL y nombre vacíos: borra todas las cookies de todos los dominios del perfil global.
    if manager.delete_cookies(Some(&empty), Some(&empty), Some(&mut callback)) != 0 {
        jupiter_core::i18n::t(lang, "privacy.clear_cookies_ok").to_string()
    } else {
        jupiter_core::i18n::t(lang, "privacy.clear_cookies_fail").to_string()
    }
}

fn clear_cache_part(lang: jupiter_core::i18n::Lang) -> String {
    let live = if let Some(context) = request_context_get_global_context() {
        let mut callback = CacheCleared::new();
        context.clear_http_cache(Some(&mut callback));
        true
    } else {
        false
    };
    let pending = privacy::mark_cache_clear();
    match (live, pending) {
        (true, true) => {
            jupiter_core::i18n::t(lang, "privacy.clear_cache_pending").to_string()
        }
        (true, false) => jupiter_core::i18n::t(lang, "privacy.clear_cache_ok").to_string(),
        (false, true) => {
            jupiter_core::i18n::t(lang, "privacy.clear_cache_scheduled").to_string()
        }
        (false, false) => jupiter_core::i18n::t(lang, "privacy.clear_cache_fail").to_string(),
    }
}

fn clear(kind: ClearKind, lang: jupiter_core::i18n::Lang) -> String {
    let mut parts: Vec<String> = Vec::new();
    match kind {
        ClearKind::History => parts.push(clear_history_part(lang)),
        ClearKind::Downloads => parts.push(clear_downloads_part(lang)),
        ClearKind::Cookies => parts.push(clear_cookies_part(lang)),
        ClearKind::Cache => parts.push(clear_cache_part(lang)),
        ClearKind::All => {
            parts.push(clear_history_part(lang));
            parts.push(clear_cookies_part(lang));
            parts.push(clear_cache_part(lang));
            parts.push(clear_downloads_part(lang));
        }
    }
    let text = parts.join(" · ");
    let mut out = match text.chars().next() {
        Some(first) => {
            let mut upper = String::new();
            upper.extend(first.to_uppercase());
            upper.push_str(&text[first.len_utf8()..]);
            upper
        }
        None => String::new(),
    };
    out.push('.');
    out
}
