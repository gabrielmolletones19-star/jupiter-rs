//! Jupiter Rust — prototipo de navegador con Rust + CEF (Chromium Embedded Framework).
//!
//! Arquitectura:
//!   - Proceso principal en Rust (CEF browser process) con una `Window` de CEF Views.
//!   - Arriba: `BrowserView` con la interfaz React (pestañas, barra de direcciones, escudos).
//!   - Abajo: un `BrowserView` por pestaña (cada una con su propio renderer de Chromium).
//!   - IPC JS <-> Rust con CEF Message Router (`window.cefQuery`).
//!   - Escudos: `adblock-rust` enganchado en `ResourceRequestHandler`.

mod app;
mod bookmarks;
mod browser;
mod client;
mod config;
mod history;
mod icons;
mod native_ui;
mod shields;
mod shortcuts;
mod state;
mod youtube;

use cef::*;

fn main() -> Result<(), &'static str> {
    // La versión de API de CEF debe fijarse antes de cualquier otra llamada.
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let args = args::Args::new();
    let Some(_cmd_line) = args.as_cmd_line() else {
        return Err("no se pudieron leer los argumentos de línea de comandos");
    };

    let mut app = app::JupiterApp::new();

    // En procesos hijo (renderer, gpu, utility) CEF toma el control aquí y no retorna.
    let ret = execute_process(
        Some(args.as_main_args()),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if ret >= 0 {
        return Ok(());
    }

    // Puerto de depuración remota (CDP) para desarrollo/pruebas; 0 lo desactiva.
    let debug_port = std::env::var("JUPITER_CDP_PORT")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(9222);
    let settings = Settings {
        no_sandbox: 1,
        remote_debugging_port: debug_port,
        ..Default::default()
    };

    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) != 1
    {
        return Err("CefInitialize falló");
    }

    run_message_loop();
    shutdown();
    Ok(())
}
