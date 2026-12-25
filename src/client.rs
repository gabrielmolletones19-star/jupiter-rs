//! Handlers y delegados de CEF: cliente de pestaña (contenido), bloqueo de peticiones
//! y ventana principal con la interfaz nativa.

use cef::*;
use std::sync::Arc;

use crate::browser::{open_tab, tab_browser_closed, tab_browser_created};
use crate::engine::{self, ConsoleSignal, EngineEvent};
use crate::shields::Shields;
use crate::shortcuts;
use crate::state::{normalize_input, state};

// ---------------------------------------------------------------------------
// Pestaña de contenido: cliente, handlers y bloqueo de anuncios
// ---------------------------------------------------------------------------

wrap_client! {
    pub struct TabClient {
        tab_id: u32,
        shields: Arc<Shields>,
    }
    impl Client {
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(TabDisplayHandler::new(self.tab_id))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(TabLoadHandler::new(self.tab_id))
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(TabLifeSpanHandler::new(self.tab_id))
        }

        fn request_handler(&self) -> Option<RequestHandler> {
            Some(TabRequestHandler::new(self.shields.clone()))
        }

        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(ShortcutKeyboardHandler::new())
        }

        fn context_menu_handler(&self) -> Option<ContextMenuHandler> {
            Some(TabContextMenuHandler::new())
        }

        fn find_handler(&self) -> Option<FindHandler> {
            Some(TabFindHandler::new(self.tab_id))
        }

        fn download_handler(&self) -> Option<DownloadHandler> {
            Some(TabDownloadHandler::new(self.tab_id))
        }

        fn permission_handler(&self) -> Option<PermissionHandler> {
            Some(TabPermissionHandler::new(self.tab_id))
        }
    }
}

// Descargas múltiples: CEF pide permiso al repetir descargas del mismo sitio; como Jupiter
// guarda automáticamente en la carpeta Descargas, se acepta ese permiso y el resto sigue
// el comportamiento por defecto.
wrap_permission_handler! {
    struct TabPermissionHandler {
        tab_id: u32,
    }
    impl PermissionHandler {
        fn on_show_permission_prompt(
            &self,
            _browser: Option<&mut Browser>,
            _prompt_id: u64,
            _requesting_origin: Option<&CefString>,
            requested_permissions: u32,
            callback: Option<&mut PermissionPromptCallback>,
        ) -> i32 {
            // `get_raw()` devuelve i32 en Windows y u32 en Linux según los bindings de cef-rs.
            #[allow(clippy::unnecessary_cast)]
            let multiple_downloads = PermissionRequestTypes::MULTIPLE_DOWNLOADS.get_raw() as u32;
            if requested_permissions & multiple_downloads != 0 {
                if !engine::backend().allow_permission(self.tab_id, "multiple_downloads") {
                    return 0;
                }
                if let Some(callback) = callback {
                    callback.cont(PermissionRequestResult::ACCEPT);
                }
                return 1;
            }
            0
        }
    }
}

// Cliente mínimo para la ventana propia de DevTools: CEF Views (estilo Chrome) falla al
// crear el navegador de DevTools si `ShowDevTools` recibe un cliente nulo.
wrap_client! {
    pub struct DevToolsClient {}
    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(DevToolsLifeSpanHandler::new())
        }

        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(DevToolsKeyboardHandler::new())
        }
    }
}

// Con el foco en la ventana de DevTools, F12 / Ctrl+Mayús+I la cierran en vez de abrir
// DevTools sobre DevTools; Ctrl+Mayús+J se consume para no anidar otra ventana.
wrap_keyboard_handler! {
    struct DevToolsKeyboardHandler;
    impl KeyboardHandler {
        #[cfg(target_os = "windows")]
        fn on_pre_key_event(
            &self,
            browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::MSG>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_devtools_key(browser, event)
        }

        #[cfg(target_os = "macos")]
        fn on_pre_key_event(
            &self,
            browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: *mut u8,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_devtools_key(browser, event)
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        fn on_pre_key_event(
            &self,
            browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::XEvent>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_devtools_key(browser, event)
        }
    }
}

fn handle_devtools_key(browser: Option<&mut Browser>, event: Option<&KeyEvent>) -> i32 {
    let Some(ev) = event else { return 0 };
    if ev.type_ == KeyEventType::KEYUP || ev.type_ == KeyEventType::CHAR {
        return 0;
    }
    const MOD_SHIFT: u32 = 2;
    const MOD_CTRL: u32 = 4;
    const MOD_ALT: u32 = 8;
    const VK_I: i32 = 0x49;
    const VK_J: i32 = 0x4A;
    const VK_F12: i32 = 0x7B;
    let ctrl = ev.modifiers & MOD_CTRL != 0;
    let shift = ev.modifiers & MOD_SHIFT != 0;
    let alt = ev.modifiers & MOD_ALT != 0;
    let close = (ev.windows_key_code == VK_F12 && !ctrl && !alt)
        || (ev.windows_key_code == VK_I && ctrl && shift && !alt);
    let console = ev.windows_key_code == VK_J && ctrl && shift && !alt;
    if close {
        if let Some(browser) = browser
            && let Some(host) = browser.host() {
                host.close_browser(1);
            }
        return 1;
    }
    console as i32
}

wrap_life_span_handler! {
    struct DevToolsLifeSpanHandler {}
    impl LifeSpanHandler {
        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            1
        }
    }
}

// Descargas: se guardan automáticamente en la carpeta Descargas del usuario con nombre
// saneado/único (sin diálogo "Guardar como"); el estado se muestra en la página Descargas
// y en el botón nativo ↓ N.
wrap_download_handler! {
    struct TabDownloadHandler {
        tab_id: u32,
    }
    impl DownloadHandler {
        fn can_download(
            &self,
            _browser: Option<&mut Browser>,
            _url: Option<&CefString>,
            _request_method: Option<&CefString>,
        ) -> i32 {
            // El wrapper Rust de CEF devuelve false por defecto; sin esto se cancelan
            // todas las descargas antes de llegar a on_before_download.
            1
        }

        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> i32 {
            let (Some(item), Some(callback)) = (download_item, callback) else {
                return 0;
            };
            let id = item.id();
            let url = CefString::from(&item.url()).to_string();
            let mut name = suggested_name
                .map(CefString::to_string)
                .unwrap_or_default();
            if name.trim().is_empty() {
                name = CefString::from(&item.suggested_file_name()).to_string();
            }
            let Some(path) =
                engine::backend().begin_download(self.tab_id, id, &url, &name)
            else {
                return 0;
            };
            let c = CefString::from(path.as_str());
            callback.cont(Some(&c), 0);
            crate::native_ui::refresh_downloads_indicator();
            1
        }

        fn on_download_updated(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            callback: Option<&mut DownloadItemCallback>,
        ) {
            let Some(item) = download_item else { return };
            let id = item.id();
            let url = CefString::from(&item.url()).to_string();
            let name = CefString::from(&item.suggested_file_name()).to_string();
            let received = item.received_bytes();
            let total = item.total_bytes();
            let percent = item.percent_complete();
            let complete = item.is_complete() != 0;
            let canceled = item.is_canceled() != 0;
            let interrupted = item.is_interrupted() != 0;
            let paused = item.is_paused() != 0;
            if let Some(cb) = callback {
                if complete || canceled || interrupted {
                    crate::downloads::unregister_download_control(id);
                } else {
                    crate::downloads::register_download_control(id, cb);
                }
            }
            engine::backend().update_download(
                self.tab_id, id, &url, &name, received, total, percent, complete, canceled,
                interrupted, paused,
            );
            crate::native_ui::refresh_downloads_indicator();
        }
    }
}

// Menú contextual estándar de CEF (atrás/adelante, recargar, copiar/pegar, impresión…) al
// que se añade “Inspeccionar elemento” para abrir DevTools en el punto pulsado.
wrap_context_menu_handler! {
    struct TabContextMenuHandler;
    impl ContextMenuHandler {
        fn on_before_context_menu(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _params: Option<&mut ContextMenuParams>,
            model: Option<&mut MenuModel>,
        ) {
            let Some(model) = model else { return };
            model.add_separator();
            let label = CefString::from(jupiter_core::i18n::ta("menu.inspect"));
            model.add_item(crate::browser::INSPECT_ELEMENT_MENU_ID, Some(&label));
        }

        fn on_context_menu_command(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            params: Option<&mut ContextMenuParams>,
            command_id: i32,
            _event_flags: EventFlags,
        ) -> i32 {
            if command_id != crate::browser::INSPECT_ELEMENT_MENU_ID {
                return 0;
            }
            let (x, y) = params
                .map(|p| (p.xcoord(), p.ycoord()))
                .unwrap_or((0, 0));
            if let Some(browser) = browser
                && let Some(tab_id) = crate::browser::tab_id_for_browser(browser) {
                    crate::engine::backend().show_dev_tools(tab_id, Some((x, y)));
                }
            1
        }
    }
}

// Atajos de teclado cuando el foco está dentro de la página (BrowserView).
// El tipo de `os_event` cambia según la plataforma en los bindings de CEF.
wrap_keyboard_handler! {
    struct ShortcutKeyboardHandler;
    impl KeyboardHandler {
        // Se atiende ANTES del renderer: si no, Ctrl+W dentro de un <input> (buscar en la
        // nueva pestaña) lo consume Blink como "borrar palabra" y nunca llega a OnKeyEvent.
        #[cfg(target_os = "windows")]
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::MSG>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_key(event)
        }

        #[cfg(target_os = "macos")]
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: *mut u8,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_key(event)
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::XEvent>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            handle_key(event)
        }

        #[cfg(target_os = "windows")]
        fn on_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::MSG>,
        ) -> i32 {
            handle_key(event)
        }

        #[cfg(target_os = "macos")]
        fn on_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: *mut u8,
        ) -> i32 {
            handle_key(event)
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        fn on_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut cef::sys::XEvent>,
        ) -> i32 {
            handle_key(event)
        }
    }
}

fn handle_key(event: Option<&KeyEvent>) -> i32 {
    let Some(ev) = event else { return 0 };
    if ev.type_ == KeyEventType::KEYDOWN
        && ev.windows_key_code == 27
        && crate::native_ui::close_shields_popup_on_escape()
    {
        return 1;
    }
    shortcuts::handle(ev.windows_key_code, ev.modifiers, ev.type_) as i32
}

wrap_display_handler! {
    struct TabDisplayHandler {
        tab_id: u32,
    }
    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(CefString::to_string).unwrap_or_default();
            engine::dispatch_event(EngineEvent::TitleChanged {
                tab_id: self.tab_id,
                title,
            });
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            let main_frame = match frame {
                Some(f) => f.is_main() != 0,
                None => true,
            };
            if let Some(url) = url {
                engine::dispatch_event(EngineEvent::UrlChanged {
                    tab_id: self.tab_id,
                    url: url.to_string(),
                    main_frame,
                });
            }
        }

        fn on_favicon_urlchange(
            &self,
            _browser: Option<&mut Browser>,
            icon_urls: Option<&mut CefStringList>,
        ) {
            let urls: Vec<String> = match icon_urls {
                Some(list) => list.clone().into_iter().collect(),
                None => Vec::new(),
            };
            engine::dispatch_event(EngineEvent::FaviconUrlsChanged {
                tab_id: self.tab_id,
                urls,
            });
        }

        // Pantalla completa HTML (botón de YouTube, API Fullscreen): oculta la UI nativa y
        // pone la ventana en pantalla completa; al salir restaura las barras.
        fn on_fullscreen_mode_change(
            &self,
            _browser: Option<&mut Browser>,
            fullscreen: i32,
        ) {
            engine::dispatch_event(EngineEvent::FullscreenChanged {
                tab_id: self.tab_id,
                fullscreen: fullscreen != 0,
            });
        }

        // Canal ligero JS -> Rust (sin Message Router): el script inyectado avisa por consola
        // si la pestaña está reproduciendo audio/vídeo, para que Memory Saver no la duerma.
        fn on_console_message(
            &self,
            browser: Option<&mut Browser>,
            _level: LogSeverity,
            message: Option<&CefString>,
            _source: Option<&CefString>,
            _line: i32,
        ) -> i32 {
            let Some(msg) = message else { return 0 };
            let text = CefString::to_string(msg);
            match engine::classify_console_message(&text) {
                ConsoleSignal::SleepSnapshot(snapshot) => {
                    engine::dispatch_event(EngineEvent::SleepSnapshot {
                        tab_id: self.tab_id,
                        snapshot,
                    });
                    1
                }
                ConsoleSignal::MediaPlaying(playing) => {
                    engine::dispatch_event(EngineEvent::MediaPlayingChanged {
                        tab_id: self.tab_id,
                        playing,
                    });
                    1
                }
                ConsoleSignal::MediaUnsupported => {
                    if let Some(browser) = browser
                        && let Some(frame) = browser.main_frame() {
                            let page_url = CefString::from(&frame.url()).to_string();
                            engine::dispatch_event(EngineEvent::MediaUnsupported {
                                tab_id: self.tab_id,
                                page_url,
                            });
                        }
                    1
                }
                ConsoleSignal::CosmeticProbe { classes, ids } => {
                    if let Some(browser) = browser
                        && let Some(frame) = browser.main_frame() {
                            let page_url = CefString::from(&frame.url()).to_string();
                            engine::dispatch_event(EngineEvent::CosmeticProbe {
                                tab_id: self.tab_id,
                                page_url,
                                classes,
                                ids,
                            });
                        }
                    1
                }
                ConsoleSignal::PasswordSave { username, password } => {
                    if let Some(browser) = browser
                        && let Some(frame) = browser.main_frame() {
                            let page_url = CefString::from(&frame.url()).to_string();
                            engine::dispatch_event(EngineEvent::PasswordSave {
                                tab_id: self.tab_id,
                                page_url,
                                username,
                                password,
                            });
                        }
                    1
                }
                ConsoleSignal::CosmeticNoop => 1,
                ConsoleSignal::Other => 0,
            }
        }
    }
}

wrap_find_handler! {
    struct TabFindHandler {
        tab_id: u32,
    }
    impl FindHandler {
        fn on_find_result(
            &self,
            _browser: Option<&mut Browser>,
            _identifier: i32,
            count: i32,
            _selection_rect: Option<&Rect>,
            active_match_ordinal: i32,
            _final_update: i32,
        ) {
            engine::dispatch_event(EngineEvent::FindResult {
                tab_id: self.tab_id,
                count,
                ordinal: active_match_ordinal,
            });
        }
    }
}

wrap_load_handler! {
    struct TabLoadHandler {
        tab_id: u32,
    }
    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: i32,
            _can_go_back: i32,
            _can_go_forward: i32,
        ) {
            engine::dispatch_event(EngineEvent::LoadingChanged {
                tab_id: self.tab_id,
                loading: is_loading != 0,
            });
        }

        // Inyección temprana (cosméticos + scriptlets + avisos de cookies) y refuerzo al
        // terminar la carga por si on_load_start corre en el contexto anterior. El backend
        // neutral decide e inyecta; aquí solo se filtra el frame principal.
        fn on_load_start(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _transition_type: TransitionType,
        ) {
            let Some(frame) = frame else { return };
            if frame.is_main() == 0 {
                return;
            }
            crate::engine::backend().inject_shields(self.tab_id);
        }

        fn on_load_end(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _http_status_code: i32,
        ) {
            let Some(frame) = frame else { return };
            if frame.is_main() == 0 {
                return;
            }
            crate::engine::backend().restore_snapshot(self.tab_id);
            crate::engine::backend().inject_shields(self.tab_id);
            crate::engine::backend().inject_password_helper(self.tab_id);
        }
    }
}

wrap_life_span_handler! {
    struct TabLifeSpanHandler {
        tab_id: u32,
    }
    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let Some(browser) = browser else { return };
            tab_browser_created(self.tab_id, browser);
        }

        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            // Al cerrar una PESTAÑA (no la ventana), close_tab ya quitó su BrowserView.
            // Devolver 0 aquí haría que CEF avisara al CanClose de la ventana principal
            // para cerrar toda la app; con 1 el cierre sigue y el Browser se destruye.
            1
        }

        // DevTools en ventana propia: el navegador está envuelto en un CefBrowserView y
        // CEF intentaría por defecto un popup Views-hosted sin BrowserView (crash en
        // NotifyBrowserCreated). Con use_default_window=true usa su ventana estándar.
        fn on_before_dev_tools_popup(
            &self,
            _browser: Option<&mut Browser>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            use_default_window: Option<&mut i32>,
        ) {
            if let Some(use_default) = use_default_window {
                *use_default = 1;
            }
        }

        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let id = browser.as_ref().map(|b| b.identifier());
            tab_browser_closed(self.tab_id, id);
        }

        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: i32,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            user_gesture: i32,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut i32>,
        ) -> i32 {
            // Prototipo: en vez de ventanas emergentes, abrimos una pestaña nueva.
            // Si el popup nace de una pestaña privada, la nueva también es privada.
            if let Some(url) = target_url.map(CefString::to_string) {
                let incognito = crate::browser::tab_is_incognito(self.tab_id);
                engine::dispatch_event(EngineEvent::NewTabRequested {
                    url,
                    activate: user_gesture != 0,
                    incognito,
                });
            }
            1
        }
    }
}

wrap_request_handler! {
    struct TabRequestHandler {
        shields: Arc<Shields>,
    }
    impl RequestHandler {
        // Ajustes: los enlaces `https://jupiter.invalid/set?...` de la página de ajustes se
        // interceptan antes de navegar (ese dominio no existe ni sale a la red), se aplica el
        // cambio, se guarda y se recarga la página de ajustes con el estado nuevo.
        fn on_before_browse(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _user_gesture: i32,
            _is_redirect: i32,
        ) -> i32 {
            let Some(req) = request else { return 0 };
            let url = CefString::from(&req.url()).to_string();
            let tab_id = browser
                .as_ref()
                .and_then(|b| crate::browser::tab_id_for_browser(b));
            // Aviso de medio no soportado: abre la página actual en el navegador del sistema
            // (solo desde el marco principal; el aviso nunca se inyecta en iframes).
            if jupiter_core::media_notice::is_open_system_url(&url) {
                if frame.is_some_and(|f| f.is_main() != 0) {
                    crate::browser::open_active_in_system();
                }
                return 1;
            }
            // Solo HTTPS (opt-in): los enlaces http:// de hosts públicos se reescriben a https://.
            let https_only = crate::state::STATE
                .get()
                .and_then(|m| m.lock().ok().map(|st| st.config.https_only))
                .unwrap_or(false);
            if let Some(upgraded) = crate::config::https_upgrade_url(&url, https_only) {
                if let Some(id) = tab_id {
                    engine::backend().navigate(id, &upgraded);
                }
                return 1;
            }
            // Paleta, Ajustes, Escudos y nueva pestaña navegan por el backend neutral
            // (`navigate` sobre el frame principal), sin cargas directas con `Frame` aquí.
            if let Some(action) = crate::palette::parse_action(&url) {
                crate::browser::dispatch_palette_action(tab_id, action);
                return 1;
            }
            // Actualizaciones: «Instalar automáticamente» descarga con Rust en un hilo, verifica
            // SHA-256 y ejecuta el instalador (o deja el portable verificado).
            if crate::update::is_install(&url) {
                if let Some(id) = tab_id {
                    crate::update::start_install(id);
                }
                return 1;
            }
            // Historial: botones por navegador (`?browser=…`) o «Elegir archivo…» (diálogo nativo).
            if crate::history::is_import_action(&url) {
                if crate::history::is_file_import(&url) {
                    if let (Some(b), Some(id)) = (browser, tab_id) {
                        crate::history::prompt_import(b, id);
                    }
                } else if let Some(id) = tab_id {
                    let notice = crate::history::import_notice_from_url(&url);
                    engine::backend().navigate(id, &crate::history::page_url_with_notice(&notice));
                }
                return 1;
            }
            // Privacidad: la página y sus acciones de borrado (`?what=history|cookies|cache|
            // downloads|all`) se ejecutan en el hilo UI y recargan la página con el aviso.
            if crate::privacy::is_page_action(&url)
                && let Some(next) = crate::privacy::handle_action(&url) {
                    if let Some(id) = tab_id {
                        engine::backend().navigate(id, &next);
                    }
                    return 1;
                }
            // Descargas: «Abrir» (los PDF con el visor del sistema), «Abrir carpeta» y «Vaciar
            // lista» se ejecutan y se recarga la página de Descargas con el aviso.
            if crate::downloads::is_action(&url)
                && let Some(next) = crate::downloads::handle_action(&url) {
                    if let Some(id) = tab_id {
                        engine::backend().navigate(id, &next);
                    }
                    return 1;
                }
            // Ajustes: «Exportar ajustes» / «Importar ajustes» abren un diálogo nativo; al
            // elegir archivo se escribe/lee config.txt y se recarga Ajustes con el aviso.
            if crate::settings::is_export_action(&url) || crate::settings::is_import_action(&url) {
                if let (Some(b), Some(id)) = (browser, tab_id) {
                    if crate::settings::is_export_action(&url) {
                        crate::settings::prompt_export(b, id);
                    } else {
                        crate::settings::prompt_import(b, id);
                    }
                }
                return 1;
            }
            // Marcadores y contraseñas: los botones «Importar HTML» / «Importar CSV» abren el
            // diálogo nativo de archivo; al elegir el archivo se importa y se recarga la página
            // con el aviso de resultado.
            if crate::bookmarks::is_import_action(&url) || crate::passwords::is_import(&url) {
                if let (Some(b), Some(id)) = (browser, tab_id) {
                    if crate::bookmarks::is_import_action(&url) {
                        crate::bookmarks::prompt_import(b, id);
                    } else {
                        crate::passwords::prompt_import(b, id);
                    }
                }
                return 1;
            }
            let internal = if crate::newtab::handle_action(&url) {
                let incognito = tab_id.is_some_and(crate::browser::tab_is_incognito);
                Some(crate::state::new_tab_url_for(incognito))
            } else if crate::settings::handle_action(&url) {
                Some(crate::settings::page_url())
            } else if crate::update::handle_action(&url) {
                Some(crate::update::page_url())
            } else if let Some(next) = crate::passwords::handle_action(&url) {
                Some(next)
            } else if let Some(next) = crate::profiles::handle_action(&url) {
                Some(next)
            } else if crate::history::handle_action(&url) {
                Some(crate::history::page_url())
            } else if crate::downloads::is_open_url(&url) {
                Some(crate::downloads::page_url())
            } else {
                crate::shields_page::handle_action(&url)
                    .map(|site| crate::shields_page::page_url(&site))
            };
            if let Some(next) = internal {
                if let Some(id) = tab_id {
                    engine::backend().navigate(id, &next);
                }
                return 1;
            }
            0
        }

        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: i32,
            _is_download: i32,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut i32>,
        ) -> Option<ResourceRequestHandler> {
            let source_url = frame
                .map(|f| CefString::from(&f.url()).to_string())
                .unwrap_or_default();
            Some(AdblockHandler::new(self.shields.clone(), source_url))
        }
    }
}

wrap_resource_request_handler! {
    struct AdblockHandler {
        shields: Arc<Shields>,
        source_url: String,
    }
    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            let Some(req) = request else { return ReturnValue::CONTINUE };
            apply_chrome_client_hints(req);
            let url = CefString::from(&req.url()).to_string();
            let method = CefString::from(&req.method()).to_string();
            let kind = resource_type_str(req.resource_type());
            // `frame.url()` puede venir desfasado en la carga inicial; el primer partido
            // de cookies / referrer del propio request sí refleja la página actual.
            let first_party = CefString::from(&req.first_party_for_cookies()).to_string();
            let referrer = CefString::from(&req.referrer_url()).to_string();
            let source_url = if first_party.starts_with("http://")
                || first_party.starts_with("https://")
            {
                first_party.clone()
            } else if referrer.starts_with("http://") || referrer.starts_with("https://") {
                referrer.clone()
            } else {
                self.source_url.clone()
            };
            if self.shields.should_block(&url, &source_url, kind, &method) {
                ReturnValue::CANCEL
            } else {
                ReturnValue::CONTINUE
            }
        }
    }
}

/// Versión mayor de Chromium de CEF 158 (actualizar junto con `cef` en `Cargo.toml`).
const CHROME_MAJOR: &str = "158";

/// Identificación como Google Chrome en las Client Hints HTTP: CEF/Chromium envía
/// `Sec-CH-UA` con las marcas «Chromium» y «Not.A/Brand» (sin «Google Chrome»), lo que
/// algunos sitios (p. ej. el inicio de sesión de WhatsApp/Meta) rechazan como navegador no
/// reconocido. El `User-Agent` ya es un Chrome puro; aquí se completan `Sec-CH-UA` y
/// `Sec-CH-UA-Full-Version-List` (si el sitio ya las pidió) con la marca Google Chrome.
/// El equivalente en JavaScript (`navigator.userAgentData`) se inyecta en `app.rs`.
fn apply_chrome_client_hints(req: &Request) {
    let major = CHROME_MAJOR;
    let full = format!("{major}.0.0.0");
    let hints = [
        (
            "Sec-CH-UA",
            format!(
                "\"Google Chrome\";v=\"{major}\", \"Chromium\";v=\"{major}\", \"Not_A Brand\";v=\"24\""
            ),
        ),
        (
            "Sec-CH-UA-Full-Version-List",
            format!(
                "\"Google Chrome\";v=\"{full}\", \"Chromium\";v=\"{full}\", \"Not_A Brand\";v=\"24.0.0.0\""
            ),
        ),
    ];
    for (name, value) in hints {
        let cname = CefString::from(name);
        let existing = CefString::from(&req.header_by_name(Some(&cname))).to_string();
        if !existing.is_empty() {
            let cvalue = CefString::from(value.as_str());
            req.set_header_by_name(Some(&cname), Some(&cvalue), 1);
        }
    }
}

fn resource_type_str(t: ResourceType) -> &'static str {
    if t == ResourceType::MAIN_FRAME {
        "main_frame"
    } else if t == ResourceType::SUB_FRAME {
        "sub_frame"
    } else if t == ResourceType::STYLESHEET {
        "stylesheet"
    } else if t == ResourceType::SCRIPT {
        "script"
    } else if t == ResourceType::IMAGE || t == ResourceType::FAVICON {
        "image"
    } else if t == ResourceType::FONT_RESOURCE {
        "font"
    } else if t == ResourceType::OBJECT || t == ResourceType::PLUGIN_RESOURCE {
        "object"
    } else if t == ResourceType::MEDIA {
        "media"
    } else if t == ResourceType::XHR {
        "xhr"
    } else if t == ResourceType::PING {
        "ping"
    } else if t == ResourceType::CSP_REPORT {
        "csp_report"
    } else {
        "other"
    }
}

wrap_browser_view_delegate! {
    pub struct TabBrowserViewDelegate {
        runtime_style: RuntimeStyle,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1280,
                height: 700,
            }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            self.runtime_style
        }

        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            _popup_browser_view: Option<&mut BrowserView>,
            _is_devtools: i32,
        ) -> i32 {
            // Los popups se gestionan como pestañas en on_before_popup.
            1
        }
    }
}

// ---------------------------------------------------------------------------
// Ventana principal (con la interfaz nativa de CEF Views)
// ---------------------------------------------------------------------------

wrap_window_delegate! {
    pub struct MainWindowDelegate {}
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1280,
                height: 860,
            }
        }

        fn on_theme_changed(&self, view: Option<&mut View>) {
            if let Some(view) = view {
                view.set_background_color(crate::native_ui::window_background());
            }
        }
    }
    impl PanelDelegate {}
    impl WindowDelegate {
        /// Atajos cuando el foco está en un control nativo de la ventana (barra de direcciones,
        /// botones…). El contenido web usa `ShortcutKeyboardHandler` de su cliente de pestaña.
        fn on_keyboard_event(
            &self,
            _window: Option<&mut Window>,
            event: Option<&KeyboardInputEvent>,
        ) -> i32 {
            let Some(ev) = event else { return 0 };
            if ev.type_ == KeyEventType::KEYDOWN
                && ev.windows_key_code == 27
                && crate::native_ui::close_shields_popup_on_escape()
            {
                return 1;
            }
            shortcuts::handle(ev.windows_key_code, ev.modifiers, ev.type_) as i32
        }

        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else { return };

            // Disposición vertical: barra de pestañas + barra de herramientas + pestaña activa.
            let settings = BoxLayoutSettings {
                horizontal: 0,
                cross_axis_alignment: AxisAlignment::STRETCH,
                ..Default::default()
            };
            let layout = window.set_to_box_layout(Some(&settings));
            window.set_background_color(crate::native_ui::window_background());
            {
                let mut st = state().lock().unwrap();
                st.window = Some(window.clone());
                st.layout = layout;
            }

            crate::native_ui::build(window);
            window.show();
            // Barra de título sin texto: el logo ya identifica la app y el título de la página
            // vive en su pestaña; repetir "Jupiter Rust" o el título de la pestaña arriba sobra.
            crate::engine::backend().set_window_title("");
            crate::win_chrome::apply(window);
            // Si había pestañas guardadas de la sesión anterior, se reabren; si no, nueva pestaña.
            if !crate::browser::restore_session() {
                open_tab(crate::state::new_tab_url(), true);
            }
            // Utilidad de desarrollo/benchmark: abrir pestanas de fondo extra.
            // Ej.: JUPITER_OPEN_TABS="https://example.org|https://example.net"
            if let Ok(extra) = std::env::var("JUPITER_OPEN_TABS") {
                for u in extra.split('|').filter(|s| !s.trim().is_empty()) {
                    open_tab(normalize_input(u.trim()), false);
                }
            }
            // URLs de la línea de comandos o recibidas de otra instancia durante el arranque.
            crate::single_instance::flush_pending();
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            {
                let mut st = state().lock().unwrap();
                st.window = None;
            }
            // Red de seguridad: cerrar lo que quede vivo y salir del bucle de mensajes.
            crate::browser::close_all_browsers();
            engine::backend().quit();
        }

        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            Rect {
                x: 140,
                y: 70,
                width: 1280,
                height: 860,
            }
        }

        fn initial_show_state(&self, _window: Option<&mut Window>) -> ShowState {
            ShowState::NORMAL
        }

        // cef-rs devuelve 0 por defecto en estos tres callbacks: sin ellos la ventana nace
        // sin WS_THICKFRAME/WS_MINIMIZEBOX/WS_MAXIMIZEBOX (no se redimensiona ni minimiza).
        fn can_resize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }

        fn can_maximize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }

        fn can_minimize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }

        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            // Cerrar primero todas las pestañas; si no, CEF destruye la ventana
            // pero deja procesos/browsers huérfanos y la app no termina de salir.
            crate::browser::close_all_browsers();
            1
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}
