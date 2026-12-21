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

    let hwnd = window.window_handle().0;
    if hwnd.is_null() {
        return;
    }
    unsafe {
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
        // COLORREF = 0x00BBGGRR: borde #2B3040, caption #0B0D12, texto #E8EBF5.
        let border: u32 = 0x0040_302B;
        set(34, &border as *const u32 as *const c_void, 4);
        let caption: u32 = 0x0012_0D0B;
        set(35, &caption as *const u32 as *const c_void, 4);
        let text: u32 = 0x00F5_EBE8;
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
