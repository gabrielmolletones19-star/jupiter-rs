//! Fachada CEF del historial compartido en `jupiter-core`.
//!
//! La persistencia, consulta y render viven en `jupiter_core::history`; aquí solo se
//! inyectan la configuración activa y la marca CEF en la URL `data:`.

pub use jupiter_core::history::{HistoryEntry, recent, record, update_title};

/// URL `data:` de la página interna del historial con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::history::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
