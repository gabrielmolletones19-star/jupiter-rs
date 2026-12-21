//! Fachada CEF de las descargas nativas compartidas en `jupiter-core`.
//!
//! El estado, la sanitización de nombres, el registro de descargas y el render de la
//! página interna viven en `jupiter_core::downloads`; aquí solo se inyectan la
//! configuración activa y la marca CEF en la URL `data:`.

pub use jupiter_core::downloads::{begin_download, indicator_text, summary, tooltip_text, update_download};

/// URL `data:` de la página interna de descargas con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::downloads::page_url(&crate::page_theme::current_config(), crate::page_theme::BRAND_TAG)
}
