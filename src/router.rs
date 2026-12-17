//! Handler del Message Router de CEF: recibe los comandos JSON de la interfaz
//! (`window.cefQuery`) y los traduce a operaciones sobre el navegador.
//!
//! Solo se aceptan consultas del navegador de la interfaz (chrome UI).

use cef::wrapper::message_router::{BrowserSideCallback, BrowserSideHandler};
use std::sync::{Arc, Mutex};

use crate::state::{normalize_input, snapshot, state};

pub struct UiHandler;

impl BrowserSideHandler for UiHandler {
    fn on_query_str(
        &self,
        browser: Option<cef::Browser>,
        _frame: Option<cef::Frame>,
        _query_id: i64,
        request: &str,
        _persistent: bool,
        callback: Arc<Mutex<dyn BrowserSideCallback>>,
    ) -> bool {
        // Seguridad: las páginas web de las pestañas también tienen cefQuery inyectado;
        // solo la vista de la interfaz puede controlar el navegador.
        let from_chrome = match (&browser, state().lock().unwrap().chrome_browser_id) {
            (Some(b), Some(cid)) => {
                use cef::ImplBrowser;
                b.identifier() == cid
            }
            _ => false,
        };
        if !from_chrome {
            return false;
        }

        let parsed: Result<serde_json::Value, _> = serde_json::from_str(request);
        let value = match parsed {
            Ok(v) => v,
            Err(e) => {
                if let Ok(cb) = callback.lock() {
                    cb.failure(-2, &format!("JSON inválido: {e}"));
                }
                return true;
            }
        };

        let cmd = value.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
        match dispatch(cmd, &value) {
            Ok(resp) => {
                if let Ok(cb) = callback.lock() {
                    cb.success_str(&resp.to_string());
                }
            }
            Err(e) => {
                if let Ok(cb) = callback.lock() {
                    cb.failure(-3, &e);
                }
            }
        }
        true
    }
}

fn dispatch(cmd: &str, args: &serde_json::Value) -> Result<serde_json::Value, String> {
    match cmd {
        "state" => Ok(snapshot()),
        "navigate" => {
            let input = args.get("input").and_then(|v| v.as_str()).unwrap_or("");
            let url = normalize_input(input);
            if !url.is_empty() {
                crate::browser::navigate_active(&url);
            }
            Ok(snapshot())
        }
        "newTab" => {
            let url = args
                .get("url")
                .and_then(|v| v.as_str())
                .map(normalize_input)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "about:blank".to_string());
            crate::browser::open_tab(url, true);
            Ok(snapshot())
        }
        "closeTab" => {
            let id = args.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            crate::browser::close_tab(id);
            crate::browser::ensure_tab();
            Ok(snapshot())
        }
        "activateTab" => {
            let id = args.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            crate::browser::activate_tab(id);
            Ok(snapshot())
        }
        "back" => {
            crate::browser::active_back();
            Ok(snapshot())
        }
        "forward" => {
            crate::browser::active_forward();
            Ok(snapshot())
        }
        "reload" => {
            crate::browser::active_reload();
            Ok(snapshot())
        }
        "toggleShields" => {
            let shields = state().lock().unwrap().shields.clone();
            shields.toggle();
            Ok(snapshot())
        }
        "setChromeHeight" => {
            let height = args.get("height").and_then(|v| v.as_i64()).unwrap_or(92) as i32;
            crate::browser::set_chrome_height(height);
            Ok(snapshot())
        }
        other => Err(format!("comando desconocido: {other}")),
    }
}
