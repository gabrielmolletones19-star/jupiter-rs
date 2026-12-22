//! Traducción pura de pulsaciones de teclado a órdenes del navegador.
//!
//! No depende de CEF ni de la UI: solo recibe el código de tecla y la máscara de
//! modificadores y devuelve un [`Command`]. La fachada CEF (`src/shortcuts.rs`)
//! se encarga de filtrar KEYUP/CHAR/repetidos y de ejecutar la orden.

// Valores de `cef_event_flags_t` (independientes de la plataforma).
const MOD_SHIFT: u32 = 2;
const MOD_CTRL: u32 = 4;
const MOD_ALT: u32 = 8;
const MOD_COMMAND: u32 = 128;

// Códigos de tecla virtuales de Windows que CEF usa también en Linux/macOS.
const VK_TAB: i32 = 0x09;
const VK_PAGEUP: i32 = 0x21;
const VK_PAGEDOWN: i32 = 0x22;
const VK_LEFT: i32 = 0x25;
const VK_RIGHT: i32 = 0x27;
const VK_0: i32 = 0x30;
const VK_B: i32 = 0x42;
const VK_D: i32 = 0x44;
const VK_F: i32 = 0x46;
const VK_H: i32 = 0x48;
const VK_I: i32 = 0x49;
const VK_J: i32 = 0x4A;
const VK_K: i32 = 0x4B;
const VK_L: i32 = 0x4C;
const VK_N: i32 = 0x4E;
const VK_O: i32 = 0x4F;
const VK_R: i32 = 0x52;
const VK_T: i32 = 0x54;
const VK_W: i32 = 0x57;
const VK_ADD: i32 = 0x6B;
const VK_SUBTRACT: i32 = 0x6D;
const VK_F5: i32 = 0x74;
const VK_F11: i32 = 0x7A;
const VK_F12: i32 = 0x7B;
const VK_OEM_PLUS: i32 = 0xBB;
const VK_OEM_COMMA: i32 = 0xBC;
const VK_OEM_MINUS: i32 = 0xBD;

/// Acción de navegador que produce un atajo (función pura para poder probarla sin CEF).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewTab,
    NewPrivateTab,
    ReopenClosedTab,
    CloseTab,
    FocusAddress,
    Reload,
    Back,
    Forward,
    NextTab,
    PreviousTab,
    MoveTabLeft,
    MoveTabRight,
    History,
    ToggleBookmark,
    Bookmarks,
    ToggleBookmarksBar,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Fullscreen,
    DevTools,
    DevToolsConsole,
    Find,
    Palette,
    Settings,
}

/// Traduce una pulsación a una orden. `None` si no es un atajo nuestro.
pub fn command_for(key_code: i32, modifiers: u32) -> Option<Command> {
    let ctrl = modifiers & (MOD_CTRL | MOD_COMMAND) != 0;
    let shift = modifiers & MOD_SHIFT != 0;
    let alt = modifiers & MOD_ALT != 0;

    match key_code {
        VK_F5 if !ctrl && !alt => Some(Command::Reload),
        VK_F11 if !ctrl && !alt && !shift => Some(Command::Fullscreen),
        VK_F12 if !ctrl && !alt => Some(Command::DevTools),
        VK_I if ctrl && shift && !alt => Some(Command::DevTools),
        VK_J if ctrl && shift && !alt => Some(Command::DevToolsConsole),
        VK_LEFT if alt && !ctrl => Some(Command::Back),
        VK_RIGHT if alt && !ctrl => Some(Command::Forward),
        VK_TAB if ctrl && !alt => {
            if shift {
                Some(Command::PreviousTab)
            } else {
                Some(Command::NextTab)
            }
        }
        VK_PAGEUP if ctrl && shift && !alt => Some(Command::MoveTabLeft),
        VK_PAGEDOWN if ctrl && shift && !alt => Some(Command::MoveTabRight),
        VK_PAGEUP if ctrl && !alt => Some(Command::PreviousTab),
        VK_PAGEDOWN if ctrl && !alt => Some(Command::NextTab),
        VK_H if ctrl && !alt && !shift => Some(Command::History),
        VK_D if ctrl && !alt && !shift => Some(Command::ToggleBookmark),
        VK_O if ctrl && shift && !alt => Some(Command::Bookmarks),
        VK_B if ctrl && shift && !alt => Some(Command::ToggleBookmarksBar),
        VK_F if ctrl && !alt && !shift => Some(Command::Find),
        VK_K if ctrl && !alt && !shift => Some(Command::Palette),
        VK_OEM_COMMA if ctrl && !alt && !shift => Some(Command::Settings),
        VK_OEM_PLUS | VK_ADD if ctrl && !alt => Some(Command::ZoomIn),
        VK_OEM_MINUS | VK_SUBTRACT if ctrl && !alt => Some(Command::ZoomOut),
        VK_0 if ctrl && !alt => Some(Command::ZoomReset),
        VK_T if ctrl && !alt && !shift => Some(Command::NewTab),
        VK_N if ctrl && shift && !alt => Some(Command::NewPrivateTab),
        VK_T if ctrl && shift && !alt => Some(Command::ReopenClosedTab),
        VK_W if ctrl && !alt && !shift => Some(Command::CloseTab),
        VK_L if ctrl && !alt => Some(Command::FocusAddress),
        VK_R if ctrl && !alt => Some(Command::Reload),
        _ => None,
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
        assert_eq!(command_for(VK_D, MOD_CTRL), Some(Command::ToggleBookmark));
        assert_eq!(
            command_for(VK_O, MOD_CTRL | MOD_SHIFT),
            Some(Command::Bookmarks)
        );
        assert_eq!(
            command_for(VK_B, MOD_CTRL | MOD_SHIFT),
            Some(Command::ToggleBookmarksBar)
        );
    }

    #[test]
    fn reopen_closed_tab_shortcut() {
        assert_eq!(
            command_for(VK_T, MOD_CTRL | MOD_SHIFT),
            Some(Command::ReopenClosedTab)
        );
        assert_eq!(command_for(VK_T, MOD_CTRL | MOD_SHIFT | MOD_ALT), None);
        assert_eq!(command_for(VK_T, MOD_SHIFT), None);
        assert_eq!(command_for(VK_W, MOD_CTRL | MOD_SHIFT), None);
    }

    #[test]
    fn zoom_shortcuts() {
        assert_eq!(command_for(VK_OEM_PLUS, MOD_CTRL), Some(Command::ZoomIn));
        assert_eq!(
            command_for(VK_OEM_PLUS, MOD_CTRL | MOD_SHIFT),
            Some(Command::ZoomIn)
        );
        assert_eq!(command_for(VK_ADD, MOD_CTRL), Some(Command::ZoomIn));
        assert_eq!(command_for(VK_OEM_MINUS, MOD_CTRL), Some(Command::ZoomOut));
        assert_eq!(command_for(VK_SUBTRACT, MOD_CTRL), Some(Command::ZoomOut));
        assert_eq!(command_for(VK_0, MOD_CTRL), Some(Command::ZoomReset));
        assert_eq!(command_for(VK_OEM_PLUS, 0), None);
        assert_eq!(command_for(VK_0, 0), None);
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
    fn new_private_tab_shortcut() {
        assert_eq!(
            command_for(VK_N, MOD_CTRL | MOD_SHIFT),
            Some(Command::NewPrivateTab)
        );
        assert_eq!(command_for(VK_N, MOD_CTRL), None);
        assert_eq!(command_for(VK_N, MOD_SHIFT), None);
        assert_eq!(command_for(VK_N, 0), None);
        assert_eq!(command_for(VK_N, MOD_CTRL | MOD_SHIFT | MOD_ALT), None);
    }

    #[test]
    fn moving_tabs_with_ctrl_shift_page_keys() {
        assert_eq!(
            command_for(VK_PAGEUP, MOD_CTRL | MOD_SHIFT),
            Some(Command::MoveTabLeft)
        );
        assert_eq!(
            command_for(VK_PAGEDOWN, MOD_CTRL | MOD_SHIFT),
            Some(Command::MoveTabRight)
        );
        assert_eq!(command_for(VK_PAGEUP, MOD_SHIFT), None);
        assert_eq!(command_for(VK_PAGEDOWN, MOD_SHIFT), None);
        assert_eq!(
            command_for(VK_PAGEUP, MOD_CTRL | MOD_SHIFT | MOD_ALT),
            None
        );
        assert_eq!(
            command_for(VK_PAGEDOWN, MOD_CTRL | MOD_SHIFT | MOD_ALT),
            None
        );
    }

    #[test]
    fn function_keys() {
        assert_eq!(command_for(VK_F5, 0), Some(Command::Reload));
        assert_eq!(command_for(VK_F11, 0), Some(Command::Fullscreen));
        assert_eq!(command_for(VK_F12, 0), Some(Command::DevTools));
        assert_eq!(command_for(VK_F12, MOD_SHIFT), Some(Command::DevTools));
        assert_eq!(command_for(VK_F12, MOD_CTRL), None);
    }

    #[test]
    fn devtools_shortcuts() {
        assert_eq!(
            command_for(VK_I, MOD_CTRL | MOD_SHIFT),
            Some(Command::DevTools)
        );
        assert_eq!(
            command_for(VK_J, MOD_CTRL | MOD_SHIFT),
            Some(Command::DevToolsConsole)
        );
        assert_eq!(command_for(VK_I, MOD_CTRL), None);
        assert_eq!(command_for(VK_J, MOD_CTRL), None);
        assert_eq!(command_for(VK_I, MOD_SHIFT), None);
        assert_eq!(command_for(VK_J, MOD_CTRL | MOD_SHIFT | MOD_ALT), None);
    }

    #[test]
    fn find_and_settings_shortcuts() {
        assert_eq!(command_for(VK_F, MOD_CTRL), Some(Command::Find));
        assert_eq!(command_for(VK_OEM_COMMA, MOD_CTRL), Some(Command::Settings));
        assert_eq!(command_for(VK_F, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_OEM_COMMA, MOD_SHIFT), None);
    }

    #[test]
    fn palette_shortcut() {
        assert_eq!(command_for(VK_K, MOD_CTRL), Some(Command::Palette));
        assert_eq!(command_for(VK_K, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_K, MOD_CTRL | MOD_ALT), None);
        assert_eq!(command_for(VK_K, 0), None);
    }

    #[test]
    fn ignores_plain_letters_and_unrelated_combinations() {
        assert_eq!(command_for(VK_T, 0), None);
        assert_eq!(command_for(VK_W, 0), None);
        assert_eq!(command_for(VK_W, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_W, MOD_ALT), None);
        assert_eq!(command_for(VK_D, MOD_CTRL | MOD_SHIFT), None);
        assert_eq!(command_for(VK_O, MOD_CTRL), None);
        assert_eq!(command_for(VK_B, MOD_CTRL), None);
    }

    #[test]
    fn ctrl_shift_t_reopens_and_ctrl_shift_w_is_not_handled() {
        assert_eq!(
            command_for(VK_T, MOD_CTRL | MOD_SHIFT),
            Some(Command::ReopenClosedTab)
        );
        assert_eq!(command_for(VK_W, MOD_CTRL | MOD_SHIFT), None);
    }
}
