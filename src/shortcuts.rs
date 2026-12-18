//! Atajos de teclado globales del navegador.
//!
//! Se invocan desde dos sitios según dónde esté el foco:
//!   - `client.rs` (`KeyboardHandler`): cuando el foco está en el contenido web (BrowserView).
//!   - `client.rs` (`WindowDelegate::on_keyboard_event`): cuando el foco está en un widget
//!     nativo (barra de direcciones, botones…).
//!
//! Atajos: Ctrl+T (nueva pestaña), Ctrl+W (cerrar pestaña), Ctrl+L (foco en la barra de
//! direcciones), Ctrl+R / F5 (recargar), Alt+←/→ (atrás/adelante), Ctrl+Tab / Ctrl+Mayús+Tab
//! (siguiente/anterior pestaña; también Ctrl+Pág.Arriba / Pág.Abajo) y F11 (pantalla completa).

use cef::KeyEventType;

use crate::browser;
use crate::native_ui;

// Valores de `cef_event_flags_t` (independientes de la plataforma).
const MOD_SHIFT: u32 = 2;
const MOD_CTRL: u32 = 4;
const MOD_ALT: u32 = 8;
const MOD_COMMAND: u32 = 128;
const FLAG_IS_REPEAT: u32 = 8192;

// Códigos de tecla virtuales de Windows que CEF usa también en Linux/macOS.
const VK_TAB: i32 = 0x09;
const VK_PAGEUP: i32 = 0x21;
const VK_PAGEDOWN: i32 = 0x22;
const VK_LEFT: i32 = 0x25;
const VK_RIGHT: i32 = 0x27;
const VK_H: i32 = 0x48;
const VK_L: i32 = 0x4C;
const VK_R: i32 = 0x52;
const VK_T: i32 = 0x54;
const VK_W: i32 = 0x57;
const VK_F5: i32 = 0x74;
const VK_F11: i32 = 0x7A;

/// Acción de navegador que produce un atajo (función pura para poder probarla sin CEF).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewTab,
    CloseTab,
    FocusAddress,
    Reload,
    Back,
    Forward,
    NextTab,
    PreviousTab,
    History,
    Fullscreen,
}

/// Traduce una pulsación a una orden. `None` si no es un atajo nuestro.
pub fn command_for(key_code: i32, modifiers: u32) -> Option<Command> {
    let ctrl = modifiers & (MOD_CTRL | MOD_COMMAND) != 0;
    let shift = modifiers & MOD_SHIFT != 0;
    let alt = modifiers & MOD_ALT != 0;

    match key_code {
        VK_F5 if !ctrl && !alt => Some(Command::Reload),
        VK_F11 if !ctrl && !alt && !shift => Some(Command::Fullscreen),
        VK_LEFT if alt && !ctrl => Some(Command::Back),
        VK_RIGHT if alt && !ctrl => Some(Command::Forward),
        VK_TAB if ctrl && !alt => {
            if shift {
                Some(Command::PreviousTab)
            } else {
                Some(Command::NextTab)
            }
        }
        VK_PAGEUP if ctrl && !alt => Some(Command::PreviousTab),
        VK_PAGEDOWN if ctrl && !alt => Some(Command::NextTab),
        VK_H if ctrl && !alt && !shift => Some(Command::History),
        VK_T if ctrl && !alt && !shift => Some(Command::NewTab),
        VK_W if ctrl && !alt && !shift => Some(Command::CloseTab),
        VK_L if ctrl && !alt => Some(Command::FocusAddress),
        VK_R if ctrl && !alt => Some(Command::Reload),
        _ => None,
    }
}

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
        Command::CloseTab => browser::close_active_tab(),
        Command::FocusAddress => native_ui::focus_address(),
        Command::Reload => browser::active_reload(),
        Command::Back => browser::active_back(),
        Command::Forward => browser::active_forward(),
        Command::NextTab => browser::cycle_tab(true),
        Command::PreviousTab => browser::cycle_tab(false),
        Command::History => browser::open_history(),
        Command::Fullscreen => native_ui::toggle_fullscreen(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_shortcuts() {
        assert_eq!(command_for(VK_T, MOD_CTRL), Some(Command::NewTab));
        assert_eq!(command_for(VK_W, MOD_CTRL), Some(Command::CloseTab));
        assert_eq!(command_for(VK_L, MOD_CTRL), Some(Command::FocusAddress));
        assert_eq!(command_for(VK_R, MOD_CTRL), Some(Command::Reload));
        assert_eq!(command_for(VK_H, MOD_CTRL), Some(Command::History));
    }

    #[test]
    fn alt_navigation() {
        assert_eq!(command_for(VK_LEFT, MOD_ALT), Some(Command::Back));
        assert_eq!(command_for(VK_RIGHT, MOD_ALT), Some(Command::Forward));
        assert_eq!(command_for(VK_LEFT, MOD_CTRL | MOD_ALT), None);
    }

    #[test]
    fn tab_cycling() {
        assert_eq!(command_for(VK_TAB, MOD_CTRL), Some(Command::NextTab));
        assert_eq!(
            command_for(VK_TAB, MOD_CTRL | MOD_SHIFT),
            Some(Command::PreviousTab)
        );
        assert_eq!(command_for(VK_PAGEDOWN, MOD_CTRL), Some(Command::NextTab));
        assert_eq!(command_for(VK_PAGEUP, MOD_CTRL), Some(Command::PreviousTab));
    }

    #[test]
    fn function_keys() {
        assert_eq!(command_for(VK_F5, 0), Some(Command::Reload));
        assert_eq!(command_for(VK_F11, 0), Some(Command::Fullscreen));
    }

    #[test]
    fn ignores_plain_letters_and_unrelated_combinations() {
        assert_eq!(command_for(VK_T, 0), None);
        assert_eq!(command_for(VK_W, 0), None);
        assert_eq!(command_for(VK_T, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_W, MOD_ALT), None);
    }

    #[test]
    fn ctrl_shift_t_and_w_are_not_handled() {
        assert_eq!(command_for(VK_T, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_W, MOD_CTRL | MOD_SHIFT), None);
    }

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
