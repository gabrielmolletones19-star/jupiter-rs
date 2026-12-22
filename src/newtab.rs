//! Fachada CEF de la página de nueva pestaña / inicio compartida en `jupiter-core`.
//!
//! El HTML/CSS/JS de los widgets, accesos, buscador y fondos vive en
//! `jupiter_core::newtab`; aquí se inyectan la configuración activa y la marca CEF en la
//! URL `data:`, y se conserva la acción CEF que lee/guarda el estado global.

use jupiter_core::config::{self, Config};

#[allow(unused_imports)]
pub use jupiter_core::newtab::{ACTION_PREFIX, TITLE, apply_action_to};

/// Marca de motor que muestra la cabecera de la página de inicio de este binario CEF.
pub const PAGE_BRAND_TAG: &str = "RUST · CEF VIEWS";

/// Genera el HTML de la página de inicio con el tema configurado y la marca CEF.
/// La usa la prueba de `state.rs`; en producción la ruta es `page_url()`.
#[allow(dead_code)]
pub fn render_page(cfg: &Config) -> String {
    jupiter_core::newtab::render_page(cfg, PAGE_BRAND_TAG)
}

/// URL `data:` de la página de inicio con la marca CEF para una configuración dada.
pub fn page_url_for(cfg: &Config) -> String {
    jupiter_core::newtab::page_url(cfg, PAGE_BRAND_TAG)
}

/// URL `data:` de la página de inicio en modo normal o privado (con aviso de incógnito).
pub fn page_url_for_mode(cfg: &Config, incognito: bool) -> String {
    jupiter_core::newtab::page_url_for_mode(cfg, PAGE_BRAND_TAG, incognito)
}

/// Procesa `https://jupiter.invalid/newtab?...`. Devuelve `true` si era una acción nuestra.
/// El llamador recarga la pestaña con `state::new_tab_url()` para pintar el fondo nuevo.
pub fn handle_action(url: &str) -> bool {
    let Some(query) = url.strip_prefix(ACTION_PREFIX) else {
        return false;
    };
    let Some(lock) = crate::state::STATE.get() else {
        return true;
    };
    let Ok(st) = lock.lock() else {
        return true;
    };
    let mut cfg = st.config.clone();
    drop(st);
    if apply_action_to(&mut cfg, query) {
        let _ = config::save(&cfg);
        if let Ok(mut st) = lock.lock() {
            st.config = cfg;
        }
    }
    true
}
