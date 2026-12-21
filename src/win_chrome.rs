//! Ajustes nativos de la ventana en Windows: título oscuro, esquinas redondeadas
//! (Win11), colores de borde/caption alineados con la paleta oscura de Jupiter y Mica
//! opcional (DWM `DWMWA_SYSTEMBACKDROP_TYPE`, experimental con CEF Views).
//! Son llamadas best-effort: en Windows 10 o si DWM no lo soporta, no pasa nada.

use cef::Window;
#[cfg(target_os = "windows")]
use cef::ImplWindow;

#[cfg(target_os = "windows")]
pub fn apply(window: &Window) {
    use std::ffi::c_void;

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ExtractIconExW(
            file: *const u16,
            index: i32,
            large: *mut *mut c_void,
            small: *mut *mut c_void,
            icons: u32,
        ) -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    }

    let hwnd = window.window_handle().0;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        // Icono de la ventana (titlebar/alt-tab/taskbar): CEF Views deja el genérico azul;
        // se toma el primer grupo de iconos del propio exe (incrustado por build.rs).
        if let Ok(exe) = std::env::current_exe() {
            use std::os::windows::ffi::OsStrExt;
            let wide: Vec<u16> = exe
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let mut big: *mut c_void = std::ptr::null_mut();
            let mut small: *mut c_void = std::ptr::null_mut();
            if ExtractIconExW(wide.as_ptr(), 0, &mut big, &mut small, 1) > 0 {
                const WM_SETICON: u32 = 0x0080;
                const ICON_SMALL: usize = 0;
                const ICON_BIG: usize = 1;
                if !big.is_null() {
                    SendMessageW(hwnd.cast(), WM_SETICON, ICON_BIG, big as isize);
                }
                if !small.is_null() {
                    SendMessageW(hwnd.cast(), WM_SETICON, ICON_SMALL, small as isize);
                }
            }
        }
        let set = |attr: u32, ptr: *const c_void, size: u32| {
            let _ = DwmSetWindowAttribute(hwnd.cast(), attr, ptr, size);
        };
        // DWMWA_USE_IMMERSIVE_DARK_MODE (20 en Win10 2004+/Win11; 19 en builds previas).
        let dark: i32 = 1;
        let dark_ptr = &dark as *const i32 as *const c_void;
        set(20, dark_ptr, 4);
        set(19, dark_ptr, 4);
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33; DWMWCP_ROUND = 2.
        let round: i32 = 2;
        set(33, &round as *const i32 as *const c_void, 4);
        // COLORREF = 0x00BBGGRR: borde #2A3048, caption #090B13, texto #EFF2FF.
        let border: u32 = 0x0048_302A;
        set(34, &border as *const u32 as *const c_void, 4);
        let caption: u32 = 0x0013_0B09;
        set(35, &caption as *const u32 as *const c_void, 4);
        let text: u32 = 0x00FF_F2EF;
        set(36, &text as *const u32 as *const c_void, 4);

        // Fondo Mica (opt-in en Ajustes; experimental en CEF Views porque las vistas
        // pintan su propio fondo opaco). DWMWA_SYSTEMBACKDROP_TYPE = 38 en Win11 22H2+:
        // 2 = Mica, 1 = None. En builds 21H2 se intenta DWMWA_MICA_EFFECT = 1029.
        // Medido en Victus (Win11 26H2, build 26300): DWM acepta 38 (2↔1) y 20/33, pero
        // capturas on/off son idénticas porque CEF Views tapa el Mica; opt-in sin promocionar.
        let mica = crate::state::STATE
            .get()
            .and_then(|m| m.lock().ok().map(|st| st.config.mica))
            .unwrap_or(false);
        let backdrop: i32 = if mica { 2 } else { 1 };
        set(38, &backdrop as *const i32 as *const c_void, 4);
        let legacy_mica: i32 = if mica { 1 } else { 0 };
        set(1029, &legacy_mica as *const i32 as *const c_void, 4);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply(_window: &Window) {}
