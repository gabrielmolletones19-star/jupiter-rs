//! Fachada CEF de la página de Perfiles compartida en `jupiter-core`.
//!
//! La gestión (`profiles.txt`, creación/renombrado/borrado/cambio y render) vive en
//! `jupiter_core::profiles`; aquí se inyectan el tema y la marca CEF, se aplican las acciones
//! `https://jupiter.invalid/profiles?...` y, al cambiar de perfil, se relanza Jupiter con el
//! nuevo perfil y se cierra la ventana actual.

use cef::*;
use jupiter_core::profiles::{ACTION_BASE, apply_action};

/// URL `data:` de la página de perfiles con el tema y la marca CEF activos.
pub fn page_url() -> String {
    jupiter_core::profiles::page_url(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

/// URL `data:` de la página de perfiles con un aviso.
pub fn page_url_with_notice(notice: &str) -> String {
    jupiter_core::profiles::page_url_with_notice(
        notice,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

wrap_task! {
    struct CloseWindowTask {}
    impl Task {
        fn execute(&self) {
            let window = crate::state::state()
                .lock()
                .ok()
                .and_then(|st| st.window.clone());
            if let Some(window) = window {
                window.close();
            }
        }
    }
}

fn spawn_new_instance() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    std::process::Command::new(exe).spawn().is_ok()
}

/// Aplica una URL de la página de perfiles (`ACTION_BASE` o `ACTION_BASE?accion`).
/// Devuelve la página a la que navegar, o `None` si la URL no es nuestra.
pub fn handle_action(url: &str) -> Option<String> {
    let rest = url.strip_prefix(ACTION_BASE)?;
    if rest.is_empty() {
        return Some(page_url());
    }
    let query = rest.strip_prefix('?')?;
    let (notice, restart) = apply_action(query);
    if restart {
        if spawn_new_instance() {
            // Cerrar la ventana en el siguiente ciclo del hilo UI (no dentro del callback de
            // navegación, que aún está procesando la petición de la pestaña actual).
            let mut task = CloseWindowTask::new();
            post_task(ThreadId::UI, Some(&mut task));
            return Some(page_url_with_notice(
                &notice.unwrap_or_else(|| "Cambiando de perfil…".to_string()),
            ));
        }
        return Some(page_url_with_notice(
            "Perfil activo guardado, pero no se pudo reiniciar solo; cierra y abre Jupiter para usar el perfil nuevo.",
        ));
    }
    Some(page_url_with_notice(&notice.unwrap_or_default()))
}
