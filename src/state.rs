//! Estado compartido del prototipo (pestañas, ventana, escudos) y utilidades de URL.

use cef::*;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::AtomicI32;
use std::sync::{Arc, Mutex, OnceLock};

use crate::shields::{Shields, ShieldsSnap};

pub const START_URL: &str = "https://example.com/";
pub const SEARCH_URL: &str = "https://www.google.com/search?q=";
pub const CHROME_BASE_HEIGHT: i32 = 92;

pub static STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();
pub static ROUTER: OnceLock<Arc<cef::wrapper::message_router::BrowserSideRouter>> = OnceLock::new();

pub fn state() -> &'static Arc<Mutex<AppState>> {
    STATE.get().expect("estado no inicializado")
}

pub fn set_state(app_state: AppState) {
    let _ = STATE.set(Arc::new(Mutex::new(app_state)));
}

pub struct Tab {
    pub id: u32,
    pub view: Option<BrowserView>,
    pub browser: Option<Browser>,
    pub title: String,
    pub url: String,
    pub loading: bool,
}

pub struct AppState {
    pub window: Option<Window>,
    pub layout: Option<BoxLayout>,
    pub runtime_style: RuntimeStyle,
    pub chrome_view: Option<BrowserView>,
    pub chrome_browser: Option<Browser>,
    pub chrome_browser_id: Option<i32>,
    pub chrome_height: Arc<AtomicI32>,
    pub tabs: Vec<Tab>,
    pub active_id: Option<u32>,
    pub next_tab_id: u32,
    pub browser_count: usize,
    pub browser_to_tab: HashMap<i32, u32>,
    pub shields: Arc<Shields>,
}

impl AppState {
    pub fn new(shields: Arc<Shields>) -> Self {
        Self {
            window: None,
            layout: None,
            // ALLOY permite varias BrowserView (interfaz + una por pestaña) en la misma ventana.
            // El estilo CHROME solo admite una BrowserView por ventana.
            runtime_style: RuntimeStyle::ALLOY,
            chrome_view: None,
            chrome_browser: None,
            chrome_browser_id: None,
            chrome_height: Arc::new(AtomicI32::new(CHROME_BASE_HEIGHT)),
            tabs: Vec::new(),
            active_id: None,
            next_tab_id: 1,
            browser_count: 0,
            browser_to_tab: HashMap::new(),
            shields,
        }
    }

    pub fn tab_index(&self, id: u32) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_id.and_then(|id| self.tab_index(id)).map(|i| &self.tabs[i])
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TabSnap {
    id: u32,
    title: String,
    url: String,
    loading: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    tabs: Vec<TabSnap>,
    active_id: Option<u32>,
    can_go_back: bool,
    can_go_forward: bool,
    shields: ShieldsSnap,
}

/// Foto JSON del estado que consume la interfaz React.
pub fn snapshot() -> serde_json::Value {
    let st = state().lock().unwrap();
    let active_browser = st.active_tab().and_then(|t| t.browser.as_ref());
    let (can_go_back, can_go_forward) = match active_browser {
        Some(b) => (b.can_go_back() != 0, b.can_go_forward() != 0),
        None => (false, false),
    };
    let snap = Snapshot {
        tabs: st
            .tabs
            .iter()
            .map(|t| TabSnap {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                loading: t.loading,
            })
            .collect(),
        active_id: st.active_id,
        can_go_back,
        can_go_forward,
        shields: st.shields.snapshot(),
    };
    serde_json::to_value(snap).unwrap_or(serde_json::Value::Null)
}

/// Convierte lo que escribe el usuario en la barra de direcciones a una URL.
pub fn normalize_input(input: &str) -> String {
    let s = input.trim();
    if s.is_empty() {
        return String::new();
    }

    if let Some(idx) = s.find(':') {
        let scheme = &s[..idx];
        let valid_scheme = !scheme.is_empty()
            && scheme.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false)
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
        if valid_scheme {
            let rest = &s[idx + 1..];
            let lower = scheme.to_ascii_lowercase();
            if rest.starts_with("//")
                || matches!(
                    lower.as_str(),
                    "about" | "data" | "file" | "view-source" | "javascript" | "chrome"
                )
            {
                return s.to_string();
            }
        }
    }

    let has_space = s.chars().any(|c| c.is_whitespace());
    if !has_space && looks_like_host(s) {
        if s.starts_with("localhost") || s.starts_with("127.0.0.1") || s.starts_with("[::1]") {
            return format!("http://{s}");
        }
        return format!("https://{s}");
    }

    format!("{}{}", SEARCH_URL, percent_encode(s))
}

fn looks_like_host(s: &str) -> bool {
    if s.contains('.') && !s.starts_with('.') && !s.ends_with('.') {
        return true;
    }
    s.starts_with("localhost") || s.starts_with("127.0.0.1") || s.starts_with("[::1]")
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
