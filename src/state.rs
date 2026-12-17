//! Estado compartido del navegador (ventana, pestañas, controles nativos y escudos)
//! y utilidades de URL.

use cef::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use crate::config::Config;
use crate::shields::Shields;

pub const START_URL: &str = "https://example.com/";
pub const SEARCH_URL: &str = "https://www.google.com/search?q=";

pub static STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();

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
    pub title_btn: Option<LabelButton>,
    pub close_btn: Option<LabelButton>,
    /// Dormida = su vista/navegador se destruyó y su página está en disco.
    pub sleeping: bool,
    /// El usuario pidió que esta pestaña no se duerma automáticamente.
    pub keep_awake: bool,
    pub last_active: Instant,
    /// Historial de navegación (URLs) para atrás/adelante; sobrevive a dormir la pestaña.
    pub history: Vec<String>,
    pub history_idx: usize,
}

/// Controles nativos de CEF Views que forman la interfaz (sin React ni renderer propio).
#[allow(dead_code)]
pub struct NativeUi {
    pub tabstrip: Panel,
    pub toolbar: Panel,
    pub address: Textfield,
    pub back_btn: LabelButton,
    pub forward_btn: LabelButton,
    pub reload_btn: LabelButton,
    pub keep_btn: LabelButton,
    pub sleep_btn: LabelButton,
    pub shields_btn: LabelButton,
    pub plus_btn: LabelButton,
}

pub struct AppState {
    pub window: Option<Window>,
    pub layout: Option<BoxLayout>,
    pub runtime_style: RuntimeStyle,
    pub tabs: Vec<Tab>,
    pub active_id: Option<u32>,
    pub next_tab_id: u32,
    pub browser_count: usize,
    pub browser_to_tab: HashMap<i32, u32>,
    pub shields: Arc<Shields>,
    pub ui: Option<NativeUi>,
    pub config: Config,
}

impl AppState {
    pub fn new(shields: Arc<Shields>, config: Config) -> Self {
        Self {
            window: None,
            layout: None,
            // ALLOY permite varias BrowserView (una por pestaña) en la misma ventana.
            runtime_style: RuntimeStyle::ALLOY,
            tabs: Vec::new(),
            active_id: None,
            next_tab_id: 1,
            browser_count: 0,
            browser_to_tab: HashMap::new(),
            shields,
            ui: None,
            config,
        }
    }

    pub fn tab_index(&self, id: u32) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_id.and_then(|id| self.tab_index(id)).map(|i| &self.tabs[i])
    }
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
