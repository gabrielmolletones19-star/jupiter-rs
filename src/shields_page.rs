//! Fachada CEF de la página interna de Escudos compartida en `jupiter-core`.
//!
//! El render HTML/CSS, el parseo de `https://jupiter.invalid/shields?...` y
//! `apply_action_to` viven en `jupiter_core::shields_page`; aquí se leen el estado y los
//! Escudos activos de CEF, se inyecta la marca `Rust · CEF` en la URL `data:` y se aplican
//! las acciones sobre `STATE`, `shields`, `config.txt` y la UI nativa.

use jupiter_core::config;
use jupiter_core::shields_page::{apply_action_to, parse_action};

/// URL `data:` de la página de Escudos para el sitio indicado (puede ir vacío).
pub fn page_url(site: &str) -> String {
    let site_norm = config::normalize_domain(site).unwrap_or_default();
    let Ok(st) = crate::state::state().lock() else {
        return jupiter_core::html::data_url("");
    };
    let shields = st.shields.clone();
    let cfg = st.config.clone();
    let total = shields.total_stats();
    let site_stats = shields.site_stats(&site_norm);
    let allowlist = shields.allowlist();
    let engine_kind = shields.engine_kind();
    let site_allowed = !site_norm.is_empty() && shields.is_allowlisted(&site_norm);
    drop(st);
    jupiter_core::shields_page::page_url(
        &site_norm,
        &cfg,
        &total,
        &site_stats,
        &allowlist,
        engine_kind,
        site_allowed,
        crate::page_theme::BRAND_TAG,
    )
}

/// Aplica una acción `https://jupiter.invalid/shields?...`. Devuelve el sitio a recargar.
pub fn handle_action(url: &str) -> Option<String> {
    let (site, pairs) = parse_action(url)?;
    let mut cfg = {
        let Ok(st) = crate::state::state().lock() else {
            return Some(site);
        };
        st.config.clone()
    };
    let (changed, reset_stats) = apply_action_to(&mut cfg, &site, &pairs);
    if changed || reset_stats {
        let mut st = crate::state::state().lock().unwrap();
        if changed {
            st.config = cfg.clone();
            st.shields.set_enabled(cfg.shields_enabled);
            st.shields.set_allowlist(&cfg.shields_allowlist);
            st.shields.set_page_filters(
                cfg.cosmetic_filters,
                cfg.scriptlets,
                cfg.cookie_notices,
            );
            let _ = config::save(&cfg);
        }
        if reset_stats {
            st.shields.reset_stats();
        }
        drop(st);
        crate::native_ui::refresh_all();
    }
    Some(site)
}
