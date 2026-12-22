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
    Some(page_url_with_notice(&clear(kind)))
}

fn clear_history_part() -> String {
    let n = jupiter_core::history::clear();
    if n == 1 {
        "historial borrado (1 visita)".to_string()
    } else {
        format!("historial borrado ({n} visitas)")
    }
}

fn clear_downloads_part() -> String {
    let n = jupiter_core::downloads::clear_records();
    if n == 1 {
        "lista de descargas vaciada (1 registro; el archivo sigue en disco)".to_string()
    } else {
        format!("lista de descargas vaciada ({n} registros; los archivos siguen en disco)")
    }
}

fn clear_cookies_part() -> String {
    let Some(manager) = cookie_manager_get_global_manager(None) else {
        return "no se pudieron borrar las cookies (gestor no disponible)".to_string();
    };
    let empty = CefString::from("");
    let mut callback = CookiesDeleted::new();
    // URL y nombre vacíos: borra todas las cookies de todos los dominios del perfil global.
    if manager.delete_cookies(Some(&empty), Some(&empty), Some(&mut callback)) != 0 {
        "cookies borradas".to_string()
    } else {
        "no se pudieron borrar las cookies".to_string()
    }
}

fn clear_cache_part() -> String {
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
            "caché borrada (limpieza de disco pendiente para el próximo arranque)".to_string()
        }
        (true, false) => "caché borrada".to_string(),
        (false, true) => "limpieza de caché programada para el próximo arranque".to_string(),
        (false, false) => "no se pudo borrar la caché".to_string(),
    }
}

fn clear(kind: ClearKind) -> String {
    let mut parts: Vec<String> = Vec::new();
    match kind {
        ClearKind::History => parts.push(clear_history_part()),
        ClearKind::Downloads => parts.push(clear_downloads_part()),
        ClearKind::Cookies => parts.push(clear_cookies_part()),
        ClearKind::Cache => parts.push(clear_cache_part()),
        ClearKind::All => {
            parts.push(clear_history_part());
            parts.push(clear_cookies_part());
            parts.push(clear_cache_part());
            parts.push(clear_downloads_part());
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
