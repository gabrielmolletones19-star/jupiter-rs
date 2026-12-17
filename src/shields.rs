//! Escudos: bloqueo de anuncios y rastreadores con `adblock` (adblock-rust).
//!
//! Arranca con una lista básica integrada y, en segundo plano, descarga EasyList
//! y reemplaza el motor cuando termina. El estado es compartido entre el hilo UI
//! y los handlers de red de CEF (hilo IO).

use adblock::lists::{FilterFormat, FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BUNDLED_LIST: &str = include_str!("../resources/filters.txt");
const EASYLIST_URL: &str = "https://easylist.to/easylist/easylist.txt";
const EASYPRIVACY_URL: &str = "https://easylist.to/easylist/easyprivacy.txt";
const UBO_FILTERS_URL: &str = "https://ublockorigin.github.io/uAssets/filters/filters.txt";
const UBO_QUICK_FIXES_URL: &str = "https://ublockorigin.github.io/uAssets/filters/quick-fixes.txt";

pub struct Shields {
    inner: Mutex<Inner>,
    enabled: AtomicBool,
}

struct Inner {
    engine: Engine,
    engine_kind: &'static str,
    lists_updated_at: Option<u64>,
    total_blocked: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ShieldsSnap {
    pub enabled: bool,
    pub total_blocked: u64,
    pub engine: &'static str,
    pub lists_updated_at: Option<u64>,
}

impl Shields {
    pub fn new() -> Self {
        let engine = build_engine(BUNDLED_LIST);
        Self {
            inner: Mutex::new(Inner {
                engine,
                engine_kind: "basic",
                lists_updated_at: None,
                total_blocked: 0,
            }),
            enabled: AtomicBool::new(true),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn snapshot(&self) -> ShieldsSnap {
        let inner = self.inner.lock().unwrap();
        ShieldsSnap {
            enabled: self.enabled(),
            total_blocked: inner.total_blocked,
            engine: inner.engine_kind,
            lists_updated_at: inner.lists_updated_at,
        }
    }

    pub fn toggle(&self) -> bool {
        let next = !self.enabled();
        self.enabled.store(next, Ordering::Relaxed);
        next
    }

    /// Devuelve `true` si la petición debe bloquearse.
    pub fn should_block(&self, url: &str, source_url: &str, resource_type: &str, method: &str) -> bool {
        if !self.enabled() {
            return false;
        }
        if url.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
            return false;
        }
        // No bloquear la navegación principal en el prototipo.
        if resource_type == "main_frame" {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, resource_type, method) else {
            return false;
        };
        let mut inner = self.inner.lock().unwrap();
        let result = inner.engine.check_network_request(&req);
        if result.should_block() {
            inner.total_blocked += 1;
            true
        } else {
            false
        }
    }

    /// Descarga EasyList (o reutiliza la copia en caché) y cambia el motor.
    pub fn start_lists_update(self: &Arc<Self>) {
        let this = self.clone();
        std::thread::spawn(move || {
            let dir = cache_dir();
            let _ = std::fs::create_dir_all(&dir);
            let file = dir.join("lists-v2.txt");

            let cached = std::fs::read_to_string(&file).ok().filter(|text| {
                std::fs::metadata(&file)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map(|age| age < Duration::from_secs(7 * 24 * 3600) && text.len() > 50_000)
                    .unwrap_or(false)
            });

            let (text, updated_at) = match cached {
                Some(text) => {
                    let ts = std::fs::metadata(&file)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or_else(now_ms);
                    (text, ts)
                }
                None => match download_easylist() {
                    Ok(text) if text.len() > 50_000 => {
                        let _ = std::fs::write(&file, &text);
                        (text, now_ms())
                    }
                    _ => return, // sin red: se queda la lista básica integrada
                },
            };

            let engine = build_engine(&text);
            let Ok(mut inner) = this.inner.lock() else {
                return;
            };
            inner.engine = engine;
            inner.engine_kind = "lists";
            inner.lists_updated_at = Some(updated_at);
        });
    }
}

fn build_engine(list: &str) -> Engine {
    let mut set = FilterSet::new(false);
    set.add_filter_list(
        list.to_string(),
        ParseOptions {
            format: FilterFormat::Standard,
            ..Default::default()
        },
    );
    Engine::new_with_filter_set(set)
}

fn download_list(url: &str) -> Result<String, String> {
    let mut res = ureq::get(url)
        .header("User-Agent", "JupiterRust/0.1 (prototipo)")
        .call()
        .map_err(|e| e.to_string())?;
    res.body_mut().read_to_string().map_err(|e| e.to_string())
}

/// EasyList (anuncios) + EasyPrivacy (rastreadores) + filtros de uBlock Origin
/// (red, cosméticos y arreglos rápidos), como hace Jupiter con sus Escudos.
fn download_easylist() -> Result<String, String> {
    let ads = download_list(EASYLIST_URL)?;
    let privacy = download_list(EASYPRIVACY_URL).unwrap_or_default();
    let ubo = download_list(UBO_FILTERS_URL).unwrap_or_default();
    let quick = download_list(UBO_QUICK_FIXES_URL).unwrap_or_default();
    Ok(format!("{ads}\n{privacy}\n{ubo}\n{quick}"))
}

fn cache_dir() -> PathBuf {
    match std::env::var("LOCALAPPDATA") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir).join("JupiterRust"),
        _ => std::env::temp_dir().join("JupiterRust"),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
