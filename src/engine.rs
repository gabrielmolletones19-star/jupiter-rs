//! Capa de motor agnóstica (`EngineBackend`), eventos neutrales y backend CEF actual.
//!
//! La interfaz no expone tipos de CEF: las operaciones se identifican por el id de pestaña
//! (`u32`) y datos Rust (`&str`, `bool`, `Option<f64>`), y los callbacks del motor llegan
//! como `EngineEvent` con datos Rust. El núcleo conserva su propia lógica de pestañas,
//! historial, Memory Saver, sesión y atajos; el backend solo ejecuta acciones sobre el
//! renderer/navegador correspondiente a cada pestaña.
//!
//! Regla para evitar deadlocks: nunca llamar a un método del backend ni despachar un evento
//! con el Mutex de `state()` bloqueado, porque `CefBackend` y el manejador de eventos
//! vuelven a consultar `AppState`. Los call sites copian el id/datos bajo el Mutex, lo
//! sueltan y después invocan al backend o a `dispatch_event`.

use cef::*;

use crate::client::{TabBrowserViewDelegate, TabClient};
use crate::state::state;

/// Operaciones de pestaña independientes del motor web.
pub trait EngineBackend {
    /// Carga `url` en la pestaña `tab_id`.
    fn navigate(&self, tab_id: u32, url: &str) -> bool;

    /// Recarga la página actual de la pestaña.
    fn reload(&self, tab_id: u32) -> bool;

    /// Atrás en el historial nativo del motor.
    ///
    /// Jupiter mantiene su propio historial por pestaña (sobrevive a Memory Saver) y navega
    /// con `navigate`; se expone para paridad con otros motores y usos futuros.
    #[allow(dead_code)]
    fn go_back(&self, tab_id: u32) -> bool;

    /// Adelante en el historial nativo del motor.
    #[allow(dead_code)]
    fn go_forward(&self, tab_id: u32) -> bool;

    /// Detiene la carga en curso (aún sin botón/atajo en la UI principal).
    #[allow(dead_code)]
    fn stop(&self, tab_id: u32) -> bool;

    /// Devuelve el foco del teclado al contenido web de la pestaña.
    fn focus(&self, tab_id: u32) -> bool;

    /// Aplica un paso de zoom relativo (`Some(delta)`) o restablece al 100 % (`None`).
    fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool;

    /// Busca `query` en la página. `next` continúa desde la coincidencia actual;
    /// si es `false`, inicia una búsqueda nueva.
    fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool;

    /// Cierra la búsqueda en página y limpia el resaltado.
    fn stop_find(&self, tab_id: u32) -> bool;

    /// Ejecuta JavaScript en el frame principal con `source` como URL de origen.
    fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool;

    /// Abre o enfoca DevTools de la pestaña; con `Some((x, y))` inspecciona ese punto.
    fn show_dev_tools(&self, tab_id: u32, inspect: Option<(i32, i32)>) -> bool;

    /// Cierra DevTools si está abierto; si no, los abre (o enfoca).
    fn toggle_dev_tools(&self, tab_id: u32) -> bool;

    /// Inyecta el script de cosméticos/scriptlets/cookies de Escudos en la página actual
    /// de la pestaña si procede. Devuelve `true` si ejecutó JS.
    fn inject_shields(&self, tab_id: u32) -> bool;

    /// Inyecta el ayudante de login (autollenado con las credenciales del sitio y captura de
    /// envíos para guardar) si la bóveda está desbloqueada y la página es web.
    fn inject_password_helper(&self, tab_id: u32) -> bool;

    /// Consume el snapshot pendiente de Memory Saver de la pestaña y ejecuta el script de
    /// restauración. Devuelve `false` si no había snapshot pendiente.
    fn restore_snapshot(&self, tab_id: u32) -> bool;

    /// Prepara una descarga de la pestaña y devuelve la ruta final donde se guardará,
    /// o `None` si no se pudo preparar.
    fn begin_download(
        &self,
        tab_id: u32,
        id: u32,
        url: &str,
        suggested: &str,
    ) -> Option<String>;

    /// Actualiza el estado y progreso de una descarga ya registrada.
    #[allow(clippy::too_many_arguments)]
    fn update_download(
        &self,
        tab_id: u32,
        id: u32,
        url: &str,
        suggested: &str,
        received: i64,
        total: i64,
        percent: i32,
        complete: bool,
        canceled: bool,
        interrupted: bool,
        paused: bool,
    );

    /// Decide si se concede un permiso neutral (`"multiple_downloads"` por ahora) a la
    /// pestaña. Devuelve `true` si se acepta.
    fn allow_permission(&self, tab_id: u32, kind: &str) -> bool;

    /// Crea la vista/contenido de la pestaña para `url`, la adjunta a la ventana y la deja
    /// oculta hasta que se active. Devuelve `true` si quedó adjuntada.
    fn attach_view(&self, tab_id: u32, url: &str) -> bool;

    /// Muestra la vista de `tab_id` y oculta las demás; devuelve si la pestaña tiene un
    /// navegador vivo al que devolver el foco.
    fn show_view(&self, tab_id: u32) -> bool;

    /// Quita la vista de la ventana, la oculta y cierra su navegador (cierre o suspensión
    /// de pestaña). Devuelve `true` si había algo que soltar.
    fn detach_view(&self, tab_id: u32) -> bool;

    /// Cierra las vistas/navegadores vivos de todas las pestañas y devuelve el conteo de
    /// navegadores que había antes de cerrarlos (para decidir si salir del bucle de mensajes).
    fn close_all_views(&self) -> usize;

    /// Crea la ventana principal del navegador; el delegado del motor construye la UI nativa
    /// y restaura o abre la primera pestaña.
    fn create_main_window(&self) -> bool;

    /// Actualiza el título de la ventana principal.
    fn set_window_title(&self, title: &str) -> bool;

    /// Sale del bucle de mensajes del motor (cierre de la aplicación).
    fn quit(&self);
}

/// Nivel de zoom resultante tras un paso relativo (`Some(delta)`) o un reinicio (`None`).
///
/// CEF usa niveles logarítmicos; la UI maneja pasos de 0.5 y el rango se limita a
/// `[-3.0, 4.0]` cuantizando a medios niveles. Función pura para poder probarla sin CEF.
pub fn next_zoom_level(current: f64, step: Option<f64>) -> f64 {
    match step {
        Some(delta) => ((current + delta).clamp(-3.0, 4.0) * 2.0).round() / 2.0,
        None => 0.0,
    }
}

/// Backend CEF actual: una pestaña viva tiene un `Browser`/`BrowserView` con su renderer.
pub struct CefBackend;

impl CefBackend {
    /// Localiza el `Browser` vivo de una pestaña y suelta el Mutex antes de tocar CEF.
    fn browser_for(tab_id: u32) -> Option<Browser> {
        let st = state().lock().ok()?;
        let idx = st.tab_index(tab_id)?;
        let tab = &st.tabs[idx];
        tab.browser
            .clone()
            .or_else(|| tab.view.as_ref().and_then(|v| v.browser()))
    }

    /// Abre DevTools sobre un `Browser` vivo (ventana propia de CEF; `window_info` se ignora
    /// en BrowserView). Si `inspect` trae coordenadas, inspecciona el elemento de ese punto.
    fn open_dev_tools(browser: &Browser, inspect: Option<(i32, i32)>) -> bool {
        let Some(host) = browser.host() else {
            return false;
        };
        let settings = BrowserSettings::default();
        let point = inspect.map(|(x, y)| Point { x, y });
        let mut client = crate::client::DevToolsClient::new();
        host.show_dev_tools(None, Some(&mut client), Some(&settings), point.as_ref());
        true
    }
}

static CEF_BACKEND: CefBackend = CefBackend;

/// Backend activo del navegador. De momento siempre CEF; los call sites pasan por aquí para
/// poder enchufar WebView2 (Windows) o Servo (laboratorio) sin tocar la lógica de la UI.
pub fn backend() -> &'static dyn EngineBackend {
    &CEF_BACKEND
}

impl EngineBackend for CefBackend {
    fn navigate(&self, tab_id: u32, url: &str) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let https_only = state()
            .lock()
            .map(|st| st.config.https_only)
            .unwrap_or(false);
        let upgraded = crate::config::https_upgrade_url(url, https_only);
        let target = upgraded.as_deref().unwrap_or(url);
        let u = CefString::from(target);
        frame.load_url(Some(&u));
        true
    }

    fn reload(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.reload();
        true
    }

    fn go_back(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.go_back();
        true
    }

    fn go_forward(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.go_forward();
        true
    }

    fn stop(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        browser.stop_load();
        true
    }

    fn focus(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        host.set_focus(1);
        true
    }

    fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        let level = next_zoom_level(host.zoom_level(), step);
        host.set_zoom_level(level);
        true
    }

    fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        let text = CefString::from(query);
        host.find(
            Some(&text),
            if forward { 1 } else { 0 },
            0,
            if next { 1 } else { 0 },
        );
        true
    }

    fn stop_find(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        host.stop_finding(1);
        true
    }

    fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let code = CefString::from(source);
        let src = CefString::from(script_url);
        frame.execute_java_script(Some(&code), Some(&src), 0);
        true
    }

    fn show_dev_tools(&self, tab_id: u32, inspect: Option<(i32, i32)>) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        Self::open_dev_tools(&browser, inspect)
    }

    fn toggle_dev_tools(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(host) = browser.host() else {
            return false;
        };
        if host.has_dev_tools() != 0 {
            host.close_dev_tools();
            true
        } else {
            Self::open_dev_tools(&browser, None)
        }
    }

    fn inject_shields(&self, tab_id: u32) -> bool {
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let url = CefString::from(&frame.url()).to_string();
        let shields = {
            let Ok(st) = state().lock() else {
                return false;
            };
            st.shields.clone()
        };
        let Some(js) = shields.page_injection(&url) else {
            return false;
        };
        let code = CefString::from(js.as_str());
        let src = CefString::from("jupiter://shields/page.js");
        frame.execute_java_script(Some(&code), Some(&src), 0);
        true
    }

    fn inject_password_helper(&self, tab_id: u32) -> bool {
        // En pestañas privadas no se rellena ni se guarda nada de la bóveda de contraseñas.
        if crate::browser::tab_is_incognito(tab_id) {
            return false;
        }
        let Some(browser) = Self::browser_for(tab_id) else {
            return false;
        };
        let Some(frame) = browser.main_frame() else {
            return false;
        };
        let url = CefString::from(&frame.url()).to_string();
        let Some(js) = jupiter_core::passwords::login_helper_script(&url) else {
            return false;
        };
        let code = CefString::from(js.as_str());
        let src = CefString::from("jupiter://passwords/login.js");
        frame.execute_java_script(Some(&code), Some(&src), 0);
        true
    }

    fn restore_snapshot(&self, tab_id: u32) -> bool {
        let Some(snapshot) = crate::browser::take_restore_snapshot(tab_id) else {
            return false;
        };
        let js = crate::page_state::restore_script(&snapshot);
        self.execute_script(tab_id, &js, "jupiter://memory/restore.js")
    }

    fn begin_download(
        &self,
        _tab_id: u32,
        id: u32,
        url: &str,
        suggested: &str,
    ) -> Option<String> {
        crate::downloads::begin_download(id, url, suggested)
            .map(|path| path.to_string_lossy().into_owned())
    }

    fn update_download(
        &self,
        _tab_id: u32,
        id: u32,
        url: &str,
        suggested: &str,
        received: i64,
        total: i64,
        percent: i32,
        complete: bool,
        canceled: bool,
        interrupted: bool,
        paused: bool,
    ) {
        crate::downloads::update_download(
            id, url, suggested, received, total, percent, complete, canceled, interrupted, paused,
        )
    }

    fn allow_permission(&self, _tab_id: u32, kind: &str) -> bool {
        matches!(kind, "multiple_downloads")
    }

    fn attach_view(&self, tab_id: u32, url: &str) -> bool {
        let (style, shields, incognito) = {
            let Ok(st) = state().lock() else {
                return false;
            };
            let incognito = st
                .tab_index(tab_id)
                .map(|i| st.tabs[i].incognito)
                .unwrap_or(false);
            (st.runtime_style, st.shields.clone(), incognito)
        };
        // Las pestañas privadas usan un RequestContext CEF en memoria (sin cache_path ni
        // cookies persistentes), compartido entre ellas y soltado al cerrar la última.
        let mut private_ctx = if incognito {
            let Ok(mut st) = state().lock() else {
                return false;
            };
            if st.incognito_ctx.is_none() {
                let ctx_settings = RequestContextSettings {
                    cache_path: CefString::from(""),
                    persist_session_cookies: 0,
                    ..Default::default()
                };
                st.incognito_ctx = request_context_create_context(Some(&ctx_settings), None);
            }
            st.incognito_ctx.clone()
        } else {
            None
        };
        if incognito && private_ctx.is_none() {
            return false;
        }
        let mut client = TabClient::new(tab_id, shields);
        let mut delegate = TabBrowserViewDelegate::new(style);
        let settings = BrowserSettings::default();
        let url_c = CefString::from(url);
        let view = browser_view_create(
            Some(&mut client),
            Some(&url_c),
            Some(&settings),
            None,
            private_ctx.as_mut(),
            Some(&mut delegate),
        );
        let Some(view) = view else { return false };

        let (window, layout) = {
            let Ok(mut st) = state().lock() else {
                return false;
            };
            if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == tab_id) {
                tab.view = Some(view.clone());
            }
            (st.window.clone(), st.layout.clone())
        };
        if let Some(window) = window {
            let mut v = View::from(&view);
            window.add_child_view(Some(&mut v));
            if let Some(layout) = layout {
                layout.set_flex_for_view(Some(&mut v), 1);
            }
            v.set_visible(0);
            true
        } else {
            false
        }
    }

    fn show_view(&self, tab_id: u32) -> bool {
        let Ok(st) = state().lock() else {
            return false;
        };
        let Some(idx) = st.tab_index(tab_id) else {
            return false;
        };
        for (i, tab) in st.tabs.iter().enumerate() {
            if let Some(view) = &tab.view {
                let v = View::from(view);
                v.set_visible(if i == idx { 1 } else { 0 });
            }
        }
        st.tabs[idx].browser.is_some()
    }

    fn detach_view(&self, tab_id: u32) -> bool {
        let (view, browser, window) = {
            let Ok(mut st) = state().lock() else {
                return false;
            };
            let Some(idx) = st.tab_index(tab_id) else {
                return false;
            };
            let tab = &mut st.tabs[idx];
            (tab.view.take(), tab.browser.take(), st.window.clone())
        };
        if view.is_none() && browser.is_none() {
            return false;
        }
        if let Some(view) = view {
            let mut v = View::from(&view);
            if let Some(window) = window {
                window.remove_child_view(Some(&mut v));
            }
            v.set_visible(0);
            drop(v);
            drop(view);
        }
        if let Some(browser) = browser {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
            drop(browser);
        }
        true
    }

    fn close_all_views(&self) -> usize {
        let (browsers, count) = {
            let Ok(st) = state().lock() else {
                return 0;
            };
            let browsers: Vec<Browser> = st.tabs.iter().filter_map(|t| t.browser.clone()).collect();
            (browsers, st.browser_count)
        };
        for browser in browsers {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
        }
        count
    }

    fn create_main_window(&self) -> bool {
        let mut window_delegate = crate::client::MainWindowDelegate::new();
        window_create_top_level(Some(&mut window_delegate));
        true
    }

    fn set_window_title(&self, title: &str) -> bool {
        let window = {
            let Ok(st) = state().lock() else {
                return false;
            };
            st.window.clone()
        };
        let Some(window) = window else {
            return false;
        };
        let text = CefString::from(title);
        window.set_title(Some(&text));
        true
    }

    fn quit(&self) {
        quit_message_loop();
    }
}

// ---------------------------------------------------------------------------
// Eventos neutrales del motor -> núcleo Rust
// ---------------------------------------------------------------------------

/// Callback neutral emitido por el motor web. Solo contiene ids y datos Rust (sin tipos CEF);
/// el núcleo decide qué hacer con historial, Memory Saver, favicons, UI o búsqueda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    /// Cambió el título del documento de la pestaña.
    TitleChanged { tab_id: u32, title: String },
    /// Cambió la URL de la pestaña; solo se aplica si procede del frame principal.
    UrlChanged {
        tab_id: u32,
        url: String,
        main_frame: bool,
    },
    /// Cambió el estado de carga de la pestaña.
    LoadingChanged { tab_id: u32, loading: bool },
    /// El motor propone nuevas URLs de favicon para la pestaña.
    FaviconUrlsChanged { tab_id: u32, urls: Vec<String> },
    /// Resultado actualizado de la búsqueda en página.
    FindResult {
        tab_id: u32,
        count: i32,
        ordinal: i32,
    },
    /// Snapshot de formularios/scroll capturado antes de dormir la pestaña (Memory Saver).
    SleepSnapshot { tab_id: u32, snapshot: String },
    /// La página empezó o dejó de reproducir audio/vídeo (evita dormirla).
    MediaPlayingChanged { tab_id: u32, playing: bool },
    /// La página intentó reproducir un medio que el motor no decodifica (H.264/AAC/DRM):
    /// el núcleo muestra el aviso con el fallback «Abrir en el navegador del sistema».
    MediaUnsupported { tab_id: u32, page_url: String },
    /// Sondeo cosmético genérico de Escudos: clases/ids visibles y URL del frame principal.
    CosmeticProbe {
        tab_id: u32,
        page_url: String,
        classes: String,
        ids: String,
    },
    /// Un formulario de login se envió en la página: guardar/actualizar en la bóveda si está
    /// desbloqueada (solo con la URL del frame que lo envió).
    PasswordSave {
        tab_id: u32,
        page_url: String,
        username: String,
        password: String,
    },
    /// El motor pidió abrir una URL en una pestaña nueva (p. ej. un popup). `incognito`
    /// conserva el modo privado cuando el popup nace de una pestaña incógnito.
    NewTabRequested {
        url: String,
        activate: bool,
        incognito: bool,
    },
    /// Una pestaña entró o salió de pantalla completa HTML (vídeo, presentaciones…).
    FullscreenChanged { tab_id: u32, fullscreen: bool },
}

/// Destino de los eventos neutrales. En producción es el núcleo (`CoreEventSink`); en tests
/// se inyecta un colector falso para comprobar el despacho sin inicializar CEF.
pub trait EngineEventSink {
    fn on_event(&self, event: EngineEvent);
}

/// Núcleo Rust que traduce cada `EngineEvent` a la lógica existente de `browser.rs`.
struct CoreEventSink;

static CORE_EVENT_SINK: CoreEventSink = CoreEventSink;

impl EngineEventSink for CoreEventSink {
    fn on_event(&self, event: EngineEvent) {
        match event {
            EngineEvent::TitleChanged { tab_id, title } => {
                crate::browser::update_tab_title(tab_id, title);
            }
            EngineEvent::UrlChanged {
                tab_id,
                url,
                main_frame,
            } => {
                if main_frame {
                    crate::browser::update_tab_url(tab_id, url);
                }
            }
            EngineEvent::LoadingChanged { tab_id, loading } => {
                crate::browser::set_tab_loading(tab_id, loading);
            }
            EngineEvent::FaviconUrlsChanged { tab_id, urls } => {
                crate::browser::request_tab_favicon(tab_id, urls);
            }
            EngineEvent::FindResult {
                tab_id,
                count,
                ordinal,
            } => {
                crate::browser::on_find_result(tab_id, count, ordinal);
            }
            EngineEvent::SleepSnapshot { tab_id, snapshot } => {
                crate::browser::on_sleep_snapshot(tab_id, &snapshot);
            }
            EngineEvent::MediaPlayingChanged { tab_id, playing } => {
                crate::browser::update_tab_media(tab_id, playing);
            }
            EngineEvent::MediaUnsupported { tab_id, page_url } => {
                crate::browser::show_media_unsupported_notice(tab_id, &page_url);
            }
            EngineEvent::CosmeticProbe {
                tab_id,
                page_url,
                classes,
                ids,
            } => apply_generic_cosmetic_probe(tab_id, &page_url, &classes, &ids),
            EngineEvent::PasswordSave {
                tab_id: _,
                page_url,
                username,
                password,
            } => {
                let _ = jupiter_core::passwords::save_from_login(&page_url, &username, &password);
            }
            EngineEvent::NewTabRequested {
                url,
                activate,
                incognito,
            } => {
                let u = url.trim();
                if !u.is_empty() && u != "about:blank" {
                    crate::browser::open_tab_with(
                        crate::state::normalize_input(u),
                        activate,
                        incognito,
                    );
                }
            }
            EngineEvent::FullscreenChanged { tab_id, fullscreen } => {
                let is_active = crate::state::state()
                    .lock()
                    .ok()
                    .map(|st| st.active_id == Some(tab_id))
                    .unwrap_or(false);
                if is_active {
                    crate::native_ui::set_web_fullscreen(fullscreen);
                }
            }
        }
    }
}

/// Envía un evento neutral al núcleo. No debe llamarse con el Mutex de `state()` bloqueado.
pub fn dispatch_event(event: EngineEvent) {
    dispatch_to(&CORE_EVENT_SINK, event);
}

fn dispatch_to<S: EngineEventSink + ?Sized>(sink: &S, event: EngineEvent) {
    sink.on_event(event);
}

/// Aplica cosméticos genéricos de Escudos usando el disco de shields del estado y el backend
/// activo, sin retener el Mutex de `state()` mientras se calcula CSS o se ejecuta JS.
fn apply_generic_cosmetic_probe(tab_id: u32, page_url: &str, classes: &str, ids: &str) {
    let shields = {
        let Ok(st) = state().lock() else { return };
        st.shields.clone()
    };
    let css = shields.generic_hide_css(page_url, classes, ids);
    if css.is_empty() {
        return;
    }
    let js = crate::shields::build_apply_css_js("jup-shields-generic", &css);
    backend().execute_script(tab_id, &js, "jupiter://shields/generic.js");
}

/// Señal extraída de un mensaje de consola inyectado por los scripts de Jupiter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsoleSignal {
    /// Snapshot de formularios/scroll para Memory Saver (`SNAPSHOT_PREFIX`).
    SleepSnapshot(String),
    /// Estado de reproducción de audio/vídeo para Memory Saver.
    MediaPlaying(bool),
    /// Un `<video>`/`<audio>` del marco principal falló con error de códec no soportado.
    MediaUnsupported,
    /// Sondeo de clases/ids para cosméticos genéricos de Escudos.
    CosmeticProbe { classes: String, ids: String },
    /// Prefijo cosmético sin pares `clases|ids` válidos: se consume sin efecto.
    CosmeticNoop,
    /// Un formulario de login se envió: usuario y contraseña (ya decodificados).
    PasswordSave { username: String, password: String },
    /// Mensaje de consola normal (no pertenece al canal ligero de Jupiter).
    Other,
}

/// Clasifica el texto de un mensaje de consola en una señal neutral; función pura y testeable.
pub fn classify_console_message(text: &str) -> ConsoleSignal {
    if let Some(rest) = text.strip_prefix(crate::page_state::SNAPSHOT_PREFIX) {
        return ConsoleSignal::SleepSnapshot(rest.to_string());
    }
    if let Some(rest) = text.strip_prefix("__JUPITER_MEDIA__:") {
        return ConsoleSignal::MediaPlaying(rest.trim().starts_with('1'));
    }
    if text.starts_with("__JUPITER_MEDIA_UNSUPPORTED__") {
        return ConsoleSignal::MediaUnsupported;
    }
    if let Some(rest) = text.strip_prefix("__JUPITER_COSMETIC__:") {
        return match rest.trim().split_once('|') {
            Some((classes, ids)) => ConsoleSignal::CosmeticProbe {
                classes: classes.to_string(),
                ids: ids.to_string(),
            },
            None => ConsoleSignal::CosmeticNoop,
        };
    }
    if let Some(rest) = text.strip_prefix(jupiter_core::passwords::PASSWORD_SAVE_PREFIX) {
        if let Some((user, pass)) = rest.split_once('|') {
            return ConsoleSignal::PasswordSave {
                username: jupiter_core::html::percent_decode(user),
                password: jupiter_core::html::percent_decode(pass),
            };
        }
        return ConsoleSignal::Other;
    }
    ConsoleSignal::Other
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug, Clone, PartialEq)]
    enum Call {
        Navigate(u32, String),
        Reload(u32),
        GoBack(u32),
        GoForward(u32),
        Stop(u32),
        Focus(u32),
        Zoom(u32, Option<f64>),
        Find(u32, String, bool, bool),
        StopFind(u32),
        ExecuteScript(u32, String, String),
        ShowDevTools(u32, Option<(i32, i32)>),
        ToggleDevTools(u32),
        InjectShields(u32),
        InjectPasswordHelper(u32),
        RestoreSnapshot(u32),
        BeginDownload(u32, u32, String, String),
        UpdateDownload(u32, u32, String, String, i64, i64, i32, bool, bool, bool, bool),
        AllowPermission(u32, String),
        AttachView(u32, String),
        ShowView(u32),
        DetachView(u32),
        CloseAllViews,
        CreateMainWindow,
        SetWindowTitle(String),
        Quit,
    }

    /// Backend falso que registra las operaciones sin depender de CEF ni del estado global.
    #[derive(Default)]
    struct FakeBackend {
        calls: RefCell<Vec<Call>>,
    }

    impl FakeBackend {
        fn record(&self, call: Call) -> bool {
            self.calls.borrow_mut().push(call);
            true
        }
    }

    impl EngineBackend for FakeBackend {
        fn navigate(&self, tab_id: u32, url: &str) -> bool {
            self.record(Call::Navigate(tab_id, url.to_string()))
        }

        fn reload(&self, tab_id: u32) -> bool {
            self.record(Call::Reload(tab_id))
        }

        fn go_back(&self, tab_id: u32) -> bool {
            self.record(Call::GoBack(tab_id))
        }

        fn go_forward(&self, tab_id: u32) -> bool {
            self.record(Call::GoForward(tab_id))
        }

        fn stop(&self, tab_id: u32) -> bool {
            self.record(Call::Stop(tab_id))
        }

        fn focus(&self, tab_id: u32) -> bool {
            self.record(Call::Focus(tab_id))
        }

        fn zoom(&self, tab_id: u32, step: Option<f64>) -> bool {
            self.record(Call::Zoom(tab_id, step))
        }

        fn find(&self, tab_id: u32, query: &str, forward: bool, next: bool) -> bool {
            self.record(Call::Find(tab_id, query.to_string(), forward, next))
        }

        fn stop_find(&self, tab_id: u32) -> bool {
            self.record(Call::StopFind(tab_id))
        }

        fn execute_script(&self, tab_id: u32, source: &str, script_url: &str) -> bool {
            self.record(Call::ExecuteScript(
                tab_id,
                source.to_string(),
                script_url.to_string(),
            ))
        }

        fn show_dev_tools(&self, tab_id: u32, inspect: Option<(i32, i32)>) -> bool {
            self.record(Call::ShowDevTools(tab_id, inspect))
        }

        fn toggle_dev_tools(&self, tab_id: u32) -> bool {
            self.record(Call::ToggleDevTools(tab_id))
        }

        fn inject_shields(&self, tab_id: u32) -> bool {
            self.record(Call::InjectShields(tab_id))
        }

        fn inject_password_helper(&self, tab_id: u32) -> bool {
            self.record(Call::InjectPasswordHelper(tab_id))
        }

        fn restore_snapshot(&self, tab_id: u32) -> bool {
            self.record(Call::RestoreSnapshot(tab_id))
        }

        fn begin_download(
            &self,
            tab_id: u32,
            id: u32,
            url: &str,
            suggested: &str,
        ) -> Option<String> {
            self.calls.borrow_mut().push(Call::BeginDownload(
                tab_id,
                id,
                url.to_string(),
                suggested.to_string(),
            ));
            Some("/tmp/descarga.txt".into())
        }

        fn update_download(
            &self,
            tab_id: u32,
            id: u32,
            url: &str,
            suggested: &str,
            received: i64,
            total: i64,
            percent: i32,
            complete: bool,
            canceled: bool,
            interrupted: bool,
            paused: bool,
        ) {
            self.calls.borrow_mut().push(Call::UpdateDownload(
                tab_id,
                id,
                url.to_string(),
                suggested.to_string(),
                received,
                total,
                percent,
                complete,
                canceled,
                interrupted,
                paused,
            ));
        }

        fn allow_permission(&self, tab_id: u32, kind: &str) -> bool {
            self.calls
                .borrow_mut()
                .push(Call::AllowPermission(tab_id, kind.to_string()));
            matches!(kind, "multiple_downloads")
        }

        fn attach_view(&self, tab_id: u32, url: &str) -> bool {
            self.record(Call::AttachView(tab_id, url.to_string()))
        }

        fn show_view(&self, tab_id: u32) -> bool {
            self.record(Call::ShowView(tab_id))
        }

        fn detach_view(&self, tab_id: u32) -> bool {
            self.record(Call::DetachView(tab_id))
        }

        fn close_all_views(&self) -> usize {
            self.calls.borrow_mut().push(Call::CloseAllViews);
            2
        }

        fn create_main_window(&self) -> bool {
            self.record(Call::CreateMainWindow)
        }

        fn set_window_title(&self, title: &str) -> bool {
            self.record(Call::SetWindowTitle(title.to_string()))
        }

        fn quit(&self) {
            self.calls.borrow_mut().push(Call::Quit);
        }
    }

    #[test]
    fn backend_trait_dispatches_tab_operations_without_cef_types() {
        let fake = FakeBackend::default();
        let engine: &dyn EngineBackend = &fake;

        assert!(engine.navigate(7, "https://example.com"));
        assert!(engine.reload(7));
        assert!(engine.go_back(7));
        assert!(engine.go_forward(7));
        assert!(engine.stop(7));
        assert!(engine.focus(7));
        assert!(engine.zoom(7, Some(0.5)));
        assert!(engine.zoom(7, None));
        assert!(engine.find(7, "gato", true, false));
        assert!(engine.stop_find(7));
        assert!(engine.execute_script(7, "1 + 1", "jupiter://test.js"));
        assert!(engine.show_dev_tools(7, Some((12, 34))));
        assert!(engine.show_dev_tools(7, None));
        assert!(engine.toggle_dev_tools(7));
        assert!(engine.inject_shields(7));
        assert!(engine.restore_snapshot(7));
        assert_eq!(
            engine.begin_download(7, 11, "https://example.com/archivo.bin", "archivo.bin"),
            Some("/tmp/descarga.txt".into())
        );
        engine.update_download(
            7,
            11,
            "https://example.com/archivo.bin",
            "archivo.bin",
            50,
            100,
            50,
            false,
            false,
            false,
            true,
        );
        assert!(engine.allow_permission(7, "multiple_downloads"));
        assert!(!engine.allow_permission(7, "geolocation"));
        assert!(engine.attach_view(7, "https://example.com"));
        assert!(engine.show_view(7));
        assert!(engine.detach_view(7));
        assert_eq!(engine.close_all_views(), 2);
        assert!(engine.create_main_window());
        assert!(engine.set_window_title("Ejemplo — Jupiter Rust"));
        engine.quit();

        assert_eq!(
            fake.calls.borrow().as_slice(),
            &[
                Call::Navigate(7, "https://example.com".into()),
                Call::Reload(7),
                Call::GoBack(7),
                Call::GoForward(7),
                Call::Stop(7),
                Call::Focus(7),
                Call::Zoom(7, Some(0.5)),
                Call::Zoom(7, None),
                Call::Find(7, "gato".into(), true, false),
                Call::StopFind(7),
                Call::ExecuteScript(7, "1 + 1".into(), "jupiter://test.js".into()),
                Call::ShowDevTools(7, Some((12, 34))),
                Call::ShowDevTools(7, None),
                Call::ToggleDevTools(7),
                Call::InjectShields(7),
                Call::RestoreSnapshot(7),
                Call::BeginDownload(
                    7,
                    11,
                    "https://example.com/archivo.bin".into(),
                    "archivo.bin".into(),
                ),
                Call::UpdateDownload(
                    7,
                    11,
                    "https://example.com/archivo.bin".into(),
                    "archivo.bin".into(),
                    50,
                    100,
                    50,
                    false,
                    false,
                    false,
                    true,
                ),
                Call::AllowPermission(7, "multiple_downloads".into()),
                Call::AllowPermission(7, "geolocation".into()),
                Call::AttachView(7, "https://example.com".into()),
                Call::ShowView(7),
                Call::DetachView(7),
                Call::CloseAllViews,
                Call::CreateMainWindow,
                Call::SetWindowTitle("Ejemplo — Jupiter Rust".into()),
                Call::Quit,
            ]
        );
    }

    #[test]
    fn zoom_steps_are_clamped_and_quantized() {
        assert_eq!(next_zoom_level(0.0, Some(0.5)), 0.5);
        assert_eq!(next_zoom_level(0.5, Some(0.5)), 1.0);
        assert_eq!(next_zoom_level(0.0, Some(-0.5)), -0.5);
        // El paso se cuantiza a medios niveles tras aplicar el delta.
        assert_eq!(next_zoom_level(1.2, Some(0.1)), 1.5);
        assert_eq!(next_zoom_level(4.0, Some(0.5)), 4.0);
        assert_eq!(next_zoom_level(-3.0, Some(-0.5)), -3.0);
        assert_eq!(next_zoom_level(2.0, None), 0.0);
    }

    /// Colector falso de eventos neutrales, sin CEF ni estado global.
    #[derive(Default)]
    struct RecordingSink {
        events: RefCell<Vec<EngineEvent>>,
    }

    impl EngineEventSink for RecordingSink {
        fn on_event(&self, event: EngineEvent) {
            self.events.borrow_mut().push(event);
        }
    }

    #[test]
    fn neutral_events_dispatch_to_sink_with_rust_data() {
        let sink = RecordingSink::default();
        let events = vec![
            EngineEvent::TitleChanged {
                tab_id: 3,
                title: "Ejemplo".into(),
            },
            EngineEvent::UrlChanged {
                tab_id: 3,
                url: "https://example.com/".into(),
                main_frame: true,
            },
            EngineEvent::UrlChanged {
                tab_id: 3,
                url: "https://frame.example/".into(),
                main_frame: false,
            },
            EngineEvent::LoadingChanged {
                tab_id: 3,
                loading: true,
            },
            EngineEvent::FaviconUrlsChanged {
                tab_id: 3,
                urls: vec!["https://example.com/favicon.ico".into()],
            },
            EngineEvent::FindResult {
                tab_id: 3,
                count: 4,
                ordinal: 2,
            },
            EngineEvent::SleepSnapshot {
                tab_id: 3,
                snapshot: "{\"scrollY\":10}".into(),
            },
            EngineEvent::MediaPlayingChanged {
                tab_id: 3,
                playing: true,
            },
            EngineEvent::MediaUnsupported {
                tab_id: 3,
                page_url: "https://example.com/".into(),
            },
            EngineEvent::CosmeticProbe {
                tab_id: 3,
                page_url: "https://example.com/".into(),
                classes: "ad-1,ad-2".into(),
                ids: "banner".into(),
            },
            EngineEvent::NewTabRequested {
                url: "https://example.org/".into(),
                activate: true,
                incognito: false,
            },
            EngineEvent::FullscreenChanged {
                tab_id: 3,
                fullscreen: true,
            },
        ];
        for event in events.clone() {
            dispatch_to(&sink, event);
        }
        assert_eq!(sink.events.borrow().as_slice(), events.as_slice());
    }

    #[test]
    fn console_messages_classify_into_neutral_signals() {
        assert_eq!(
            classify_console_message("__JUPITER_SLEEP_STATE__:{\"scrollY\":42}"),
            ConsoleSignal::SleepSnapshot("{\"scrollY\":42}".into())
        );
        assert_eq!(
            classify_console_message("__JUPITER_MEDIA__:1"),
            ConsoleSignal::MediaPlaying(true)
        );
        assert_eq!(
            classify_console_message("__JUPITER_MEDIA__: 0"),
            ConsoleSignal::MediaPlaying(false)
        );
        assert_eq!(
            classify_console_message("__JUPITER_MEDIA_UNSUPPORTED__"),
            ConsoleSignal::MediaUnsupported
        );
        assert_eq!(
            classify_console_message("__JUPITER_COSMETIC__:ad-1,ad-2|banner,anuncio"),
            ConsoleSignal::CosmeticProbe {
                classes: "ad-1,ad-2".into(),
                ids: "banner,anuncio".into(),
            }
        );
        assert_eq!(
            classify_console_message("__JUPITER_COSMETIC__:sin-separador"),
            ConsoleSignal::CosmeticNoop
        );
        assert_eq!(
            classify_console_message(
                "__JUPITER_PW_SAVE__ana%40example.com|p%26%3C%7C%20%20"
            ),
            ConsoleSignal::PasswordSave {
                username: "ana@example.com".into(),
                password: "p&<|  ".into(),
            }
        );
        assert_eq!(
            classify_console_message("__JUPITER_PW_SAVE__sin-separador"),
            ConsoleSignal::Other
        );
        assert_eq!(
            classify_console_message("hola desde la página"),
            ConsoleSignal::Other
        );
    }
}
