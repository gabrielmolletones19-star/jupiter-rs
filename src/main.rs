#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Jupiter Rust — navegador escrito en Rust + CEF (Chromium Embedded Framework).
//!
//! Arquitectura:
//!   - Proceso principal en Rust (CEF browser process) con una `Window` de CEF Views.
//!   - Interfaz nativa en Rust (`native_ui.rs` + widgets CEF Views): pestañas, barra de
//!     direcciones con autocompletado, Escudos, Memory Saver, búsqueda en página y ajustes.
//!   - Un `BrowserView` por pestaña web (cada una con su renderer de Chromium); las pestañas
//!     dormidas (Memory Saver) se paginan comprimidas a disco y destruyen su renderer.
//!   - Páginas internas bajo demanda (`data:`): nueva pestaña, historial, marcadores y ajustes.
//!   - Escudos: `adblock-rust` enganchado en `ResourceRequestHandler`; bloqueo de YouTube
//!     inyectado al crear el contexto V8 (`youtube.rs`).

mod app;
mod bookmarks;
mod browser;
mod client;
mod downloads;
mod engine;
mod games;
mod history;
mod icons;
mod native_ui;
mod newtab;
mod page_theme;
mod palette;
mod passwords;
mod privacy;
mod profiles;
mod settings;
mod shields_page;
mod shortcuts;
mod single_instance;
mod state;
mod update;
mod win_chrome;

pub use jupiter_core::{autocomplete, config, favicon, memory, page_state, shields, youtube};

use cef::*;

fn main() -> Result<(), &'static str> {
    // Helper de actualización: `jupiter-rs.exe --apply-update <archivo> [--after=<pid>]`.
    // Espera a que termine la instancia actual, ejecuta el instalador y sale sin inicializar CEF.
    if let Some(apply) = jupiter_core::update::parse_update_args(std::env::args().skip(1)) {
        return update::apply_update_helper(apply);
    }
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

    // Instancia única: si ya hay un Jupiter abierto con este perfil, se le pasan las URLs de
    // la línea de comandos y se trae su ventana al frente; este proceso sale.
    let initial_urls = single_instance::url_args(std::env::args().skip(1));
    if single_instance::forward_to_running(&initial_urls) {
        return Ok(());
    }
    single_instance::push_pending(&initial_urls, false);

    // Puerto de depuración remota (CDP) opcional para desarrollo/pruebas. Apagado por
    // defecto (0): solo se abre si se define JUPITER_CDP_PORT con un puerto > 0.
    let debug_port = std::env::var("JUPITER_CDP_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<i32>().ok())
        .filter(|p| *p > 0)
        .unwrap_or(0);
    // Perfil CEF aislado dentro de la carpeta de datos de Jupiter (o `<exe>/data` en modo
    // portable con `portable.txt`): separa cookies/caché/almacenamiento del usuario del
    // `CEF\User Data` global y persiste cookies de sesión entre reinicios.
    let data_dir = config::data_dir();
    // Limpieza de privacidad pedida desde la página Privacidad: si hay marcador, se borra la
    // caché de disco antes de que CEF la abra (no se puede borrar con CEF en marcha).
    jupiter_core::privacy::apply_startup_cleanup_in(&data_dir);
    let cef_dir = data_dir.join("cef");
    let cache_dir = cef_dir.join("cache");
    let _ = std::fs::create_dir_all(&cache_dir);
    let cache_path = cache_dir.to_string_lossy().into_owned();
    let root_cache_path = cef_dir.to_string_lossy().into_owned();
    let settings = Settings {
        no_sandbox: 1,
        remote_debugging_port: debug_port,
        cache_path: CefString::from(cache_path.as_str()),
        root_cache_path: CefString::from(root_cache_path.as_str()),
        persist_session_cookies: 1,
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
