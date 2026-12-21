//! Fachada CEF de los marcadores compartidos en `jupiter-core`.
//!
//! La persistencia, consulta y render viven en `jupiter_core::bookmarks`; aquí solo se
//! inyectan la configuración activa y la marca CEF en la URL `data:`.

pub use jupiter_core::bookmarks::{Bookmark, all, contains, toggle, update_title};

/// URL `data:` de la página interna de marcadores con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::bookmarks::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
