//! Fachada CEF del tema visual compartido en `jupiter-core`.
//!
//! Los tokens, acentos, fondos y helpers de render viven en
//! `jupiter_core::page_theme`; aquí se conserva la lectura del estado activo de CEF y
//! la marca propia del binario (`Rust · CEF`).

use crate::config::Config;

pub use jupiter_core::page_theme::{
    ACCENTS, AccentPalette, BACKGROUNDS, DEFAULT_ACCENT, accent_by_id, page_start_config,
    search_icon,
};

/// Etiqueta de motor que muestra la marca de las páginas internas de este binario CEF.
pub const BRAND_TAG: &str = "Rust · CEF";

/// Configuración activa (o la de por defecto si el estado aún no está inicializado).
pub(crate) fn current_config() -> Config {
    crate::state::STATE
        .get()
        .and_then(|m| m.lock().ok().map(|st| st.config.clone()))
        .unwrap_or_default()
}

/// Marca pequeña de la esquina superior en páginas internas de CEF.
pub fn brand() -> String {
    jupiter_core::page_theme::brand(BRAND_TAG)
}
