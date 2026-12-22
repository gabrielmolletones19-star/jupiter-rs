//! Atajos de teclado globales del navegador (fachada CEF).
//!
//! Se invocan desde dos sitios según dónde esté el foco:
//!   - `client.rs` (`KeyboardHandler`): cuando el foco está en el contenido web (BrowserView).
//!   - `client.rs` (`WindowDelegate::on_keyboard_event`): cuando el foco está en un widget
//!     nativo (barra de direcciones, botones…).
//!
//! La traducción de tecla + modificadores a orden vive en `jupiter_core::shortcuts`
//! (pura y reutilizable); aquí solo quedan el filtrado de eventos CEF y el despacho a
//! `browser`/`native_ui`.
//!
//! Atajos: Ctrl+T (nueva pestaña), Ctrl+Mayús+N (nueva pestaña privada/incógnito),
//! Ctrl+Mayús+T (reabrir pestaña cerrada), Ctrl+W (cerrar
//! pestaña), Ctrl+L (foco en la barra de direcciones), Ctrl+K (paleta de comandos),
//! Ctrl+R / F5 (recargar), Alt+←/→ (atrás/adelante),
//! Ctrl+Tab / Ctrl+Mayús+Tab (siguiente/anterior pestaña; también Ctrl+Pág.Arriba / Pág.Abajo),
//! Ctrl+Mayús+Pág.Arriba / Pág.Abajo (mover la pestaña activa a izquierda/derecha),
//! Ctrl+F (buscar en página), Ctrl+, (ajustes), F11 (pantalla completa) y F12 /
//! Ctrl+Mayús+I (DevTools) / Ctrl+Mayús+J (abrir DevTools para la consola).

use cef::KeyEventType;

use crate::browser;
use crate::native_ui;

pub use jupiter_core::shortcuts::{Command, command_for};

// Valor de `cef_event_flags_t` (independiente de la plataforma).
const FLAG_IS_REPEAT: u32 = 8192;

/// Procesa una pulsación de teclado; devuelve `true` si era un atajo nuestro y se consume.
pub fn handle(key_code: i32, modifiers: u32, event_type: KeyEventType) -> bool {
    if event_type == KeyEventType::KEYUP || event_type == KeyEventType::CHAR {
        return false;
    }
    // Mantener pulsado Ctrl+T no debe abrir decenas de pestañas.
    if modifiers & FLAG_IS_REPEAT != 0 {
        return false;
    }
    let Some(command) = command_for(key_code, modifiers) else {
        return false;
    };
    run(command);
    true
}

fn run(command: Command) {
    match command {
        Command::NewTab => browser::new_tab(),
        Command::NewPrivateTab => {
            browser::open_private_tab();
        }
        Command::ReopenClosedTab => {
            browser::reopen_closed_tab();
        }
        Command::CloseTab => browser::close_active_tab(),
        Command::FocusAddress => native_ui::focus_address(),
        Command::Reload => browser::active_reload(),
        Command::Back => browser::active_back(),
        Command::Forward => browser::active_forward(),
        Command::NextTab => browser::cycle_tab(true),
        Command::PreviousTab => browser::cycle_tab(false),
        Command::MoveTabLeft => {
            browser::move_active_tab(-1);
        }
        Command::MoveTabRight => {
            browser::move_active_tab(1);
        }
        Command::History => browser::open_history(),
        Command::ToggleBookmark => browser::toggle_bookmark_active(),
        Command::Bookmarks => browser::open_bookmarks(),
        Command::ToggleBookmarksBar => browser::toggle_bookmarks_bar(),
        Command::ZoomIn => browser::zoom_active(Some(0.5)),
        Command::ZoomOut => browser::zoom_active(Some(-0.5)),
        Command::ZoomReset => browser::zoom_active(None),
        Command::Fullscreen => native_ui::toggle_fullscreen(),
        Command::DevTools => browser::toggle_devtools(),
        Command::DevToolsConsole => browser::open_devtools(),
        Command::Find => browser::open_find(),
        Command::Palette => browser::open_palette(),
        Command::Settings => browser::open_settings(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOD_CTRL: u32 = 4;
    const VK_T: i32 = 0x54;

    #[test]
    fn handle_ignores_keyup_char_and_repeat() {
        assert!(!handle(VK_T, MOD_CTRL, KeyEventType::KEYUP));
        assert!(!handle(VK_T, MOD_CTRL, KeyEventType::CHAR));
        assert!(!handle(
            VK_T,
            MOD_CTRL | FLAG_IS_REPEAT,
            KeyEventType::RAWKEYDOWN
        ));
    }
}
