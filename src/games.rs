//! Fachada CEF de la página de juegos compartida en `jupiter-core`.
//!
//! El HTML/CSS/JS de 2048 y Serpiente vive en `jupiter_core::games`; aquí solo se
//! inyectan la configuración activa y la marca CEF en la URL `data:`.

#[allow(unused_imports)]
pub use jupiter_core::games::TITLE;

/// URL `data:` de la página de juegos con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::games::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
