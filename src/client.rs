//! Handlers y delegados de CEF: cliente de pestaña (contenido), bloqueo de peticiones
//! y ventana principal con la interfaz nativa.

use cef::*;
use std::sync::Arc;

use crate::browser::{open_tab, set_tab_loading, tab_browser_closed, tab_browser_created, update_tab_title, update_tab_url};
use crate::shields::Shields;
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
    }
}

wrap_display_handler! {
    struct TabDisplayHandler {
        tab_id: u32,
    }
    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(CefString::to_string).unwrap_or_default();
            update_tab_title(self.tab_id, title);
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if let Some(f) = frame {
                if f.is_main() == 0 {
                    return;
                }
            }
            if let Some(url) = url {
                update_tab_url(self.tab_id, url.to_string());
            }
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
            set_tab_loading(self.tab_id, is_loading != 0);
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
            if let Some(url) = target_url.map(CefString::to_string) {
                let u = url.trim();
                if !u.is_empty() && u != "about:blank" {
                    open_tab(normalize_input(u), user_gesture != 0);
                }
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
            let url = CefString::from(&req.url()).to_string();
            let method = CefString::from(&req.method()).to_string();
            let kind = resource_type_str(req.resource_type());
            if self.shields.should_block(&url, &self.source_url, kind, &method) {
                ReturnValue::CANCEL
            } else {
                ReturnValue::CONTINUE
            }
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
    }
    impl PanelDelegate {}
    impl WindowDelegate {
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
            open_tab(crate::state::START_URL.to_string(), true);
            // Utilidad de desarrollo/benchmark: abrir pestanas de fondo extra.
            // Ej.: JUPITER_OPEN_TABS="https://example.org|https://example.net"
            if let Ok(extra) = std::env::var("JUPITER_OPEN_TABS") {
                for u in extra.split('|').filter(|s| !s.trim().is_empty()) {
                    open_tab(normalize_input(u.trim()), false);
                }
            }
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            {
                let mut st = state().lock().unwrap();
                st.window = None;
            }
            // Red de seguridad: cerrar lo que quede vivo y salir del bucle de mensajes.
            crate::browser::close_all_browsers();
            quit_message_loop();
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
