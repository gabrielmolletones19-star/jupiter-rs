//! Fachada CEF de la página interna de Ajustes compartida en `jupiter-core`.
//!
//! El HTML/CSS, la lectura de `https://jupiter.invalid/set?...` y la aplicación de
//! opciones (`apply_query_to`) viven en `jupiter_core::settings`; aquí se inyectan la
//! configuración activa y la marca CEF, y se aplica la acción al estado global del binario.

use jupiter_core::config;
use jupiter_core::settings::{ACTION_PREFIX, apply_query_to};

/// URL `data:` de la página de ajustes con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::settings::page_url(&crate::page_theme::current_config(), crate::page_theme::BRAND_TAG)
}

/// Aplica una acción `https://jupiter.invalid/set?...`. Devuelve `true` si era nuestra.
pub fn handle_action(url: &str) -> bool {
    let Some(query) = url.strip_prefix(ACTION_PREFIX) else {
        return false;
    };
    let mut cfg = crate::page_theme::current_config();
    if apply_query_to(&mut cfg, query) {
        {
            let mut st = crate::state::state().lock().unwrap();
            st.config = cfg.clone();
            st.shields.set_enabled(cfg.shields_enabled);
            st.shields.set_allowlist(&cfg.shields_allowlist);
            st.shields.set_page_filters(
                cfg.cosmetic_filters,
                cfg.scriptlets,
                cfg.cookie_notices,
            );
        }
        let _ = config::save(&cfg);
        crate::native_ui::refresh_all();
        crate::native_ui::apply_window_theme();
    }
    true
}
