//! Fachada CEF de la página interna de Actualizaciones compartida en `jupiter-core`.
//!
//! El HTML/JS de comprobación de GitHub Releases vive en `jupiter_core::update`; aquí se
//! inyectan la versión del binario y el tema/marca CEF activos.

use jupiter_core::update::OPEN_URL;

/// `true` si la URL es la acción interna que abre esta página (`jupiter.invalid/update`).
pub fn handle_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(OPEN_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

/// URL `data:` de la página de actualizaciones con la versión del binario y el tema activos.
pub fn page_url() -> String {
    jupiter_core::update::page_url(
        env!("CARGO_PKG_VERSION"),
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}
