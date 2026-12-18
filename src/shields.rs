//! Escudos: bloqueo de anuncios y rastreadores con `adblock` (adblock-rust).
//!
//! Arranca con una lista básica integrada y, en segundo plano, descarga EasyList,
//! EasyPrivacy y los filtros de uBlock Origin, y reemplaza el motor cuando termina.
//! El estado es compartido entre el hilo UI y los handlers de red de CEF (hilo IO).
//!
//! Además del interruptor global (`shields_enabled`), lleva una allowlist por dominio
//! (`shields_allowlist` en `config.txt`) y contadores reales globales y por sitio,
//! desglosados por tipo de recurso bloqueado.

use adblock::Engine;
use adblock::lists::{FilterFormat, FilterSet, ParseOptions};
use adblock::request::Request;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BUNDLED_LIST: &str = include_str!("../resources/filters.txt");
const EASYLIST_URL: &str = "https://easylist.to/easylist/easylist.txt";
const EASYPRIVACY_URL: &str = "https://easylist.to/easylist/easyprivacy.txt";
const UBO_FILTERS_URL: &str = "https://ublockorigin.github.io/uAssets/filters/filters.txt";
const UBO_QUICK_FIXES_URL: &str = "https://ublockorigin.github.io/uAssets/filters/quick-fixes.txt";

/// Etiquetas de los tipos de recurso que contamos (mismo orden que `type_index`).
pub const TYPE_LABELS: [&str; 8] = [
    "Scripts",
    "Imágenes",
    "XHR/fetch",
    "Subframes",
    "Estilos",
    "Media",
    "Fuentes",
    "Otros",
];

/// Contadores de bloqueos desglosados por tipo de recurso.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockStats {
    pub by_type: [u64; 8],
}

impl BlockStats {
    pub fn total(&self) -> u64 {
        self.by_type.iter().sum()
    }

    pub fn record(&mut self, resource_type: &str) {
        self.by_type[type_index(resource_type)] += 1;
    }

    /// Solo los tipos con algún bloqueo, para pintar el desglose en la página de Escudos.
    pub fn breakdown(&self) -> Vec<(&'static str, u64)> {
        TYPE_LABELS
            .iter()
            .enumerate()
            .filter_map(|(i, label)| {
                let n = self.by_type[i];
                (n > 0).then_some((*label, n))
            })
            .collect()
    }
}

pub fn type_index(resource_type: &str) -> usize {
    match resource_type {
        "script" => 0,
        "image" | "favicon" => 1,
        "xhr" | "ping" => 2,
        "sub_frame" | "main_frame" | "object" | "plugin_resource" => 3,
        "stylesheet" => 4,
        "media" => 5,
        "font_resource" => 6,
        _ => 7,
    }
}

/// Host normalizado de una URL (sin esquema, ruta, puerto ni `www.`).
pub fn site_of(url: &str) -> String {
    crate::config::normalize_domain(url).unwrap_or_default()
}

pub struct Shields {
    inner: Mutex<Inner>,
    enabled: AtomicBool,
    allowlist: Mutex<Vec<String>>,
}

struct Inner {
    engine: Engine,
    engine_kind: &'static str,
    #[allow(dead_code)]
    lists_updated_at: Option<u64>,
    total: BlockStats,
    sites: HashMap<String, BlockStats>,
}

impl Shields {
    pub fn new(enabled: bool) -> Self {
        let engine = build_engine(BUNDLED_LIST);
        Self {
            inner: Mutex::new(Inner {
                engine,
                engine_kind: "basic",
                lists_updated_at: None,
                total: BlockStats::default(),
                sites: HashMap::new(),
            }),
            enabled: AtomicBool::new(enabled),
            allowlist: Mutex::new(Vec::new()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Fija el estado global (se persiste en `config.txt` como `shields_enabled`).
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    /// Carga la allowlist desde la config (dominios normalizados y sin duplicados).
    pub fn set_allowlist(&self, domains: &[String]) {
        let mut list: Vec<String> = domains
            .iter()
            .filter_map(|d| crate::config::normalize_domain(d))
            .collect();
        list.sort();
        list.dedup();
        if let Ok(mut guard) = self.allowlist.lock() {
            *guard = list;
        }
    }

    pub fn allowlist(&self) -> Vec<String> {
        self.allowlist
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// ¿El dominio (o alguno de sus subdominios) está en la allowlist?
    pub fn is_allowlisted(&self, site: &str) -> bool {
        let Some(domain) = crate::config::normalize_domain(site) else {
            return false;
        };
        let Ok(guard) = self.allowlist.lock() else {
            return false;
        };
        guard
            .iter()
            .any(|entry| domain == *entry || domain.ends_with(&format!(".{entry}")))
    }

    /// Escudos activos para un sitio concreto (global activo y dominio no exento).
    pub fn enabled_for_site(&self, site: &str) -> bool {
        self.enabled() && !self.is_allowlisted(site)
    }

    pub fn total_blocked(&self) -> u64 {
        self.total_stats().total()
    }

    pub fn total_stats(&self) -> BlockStats {
        self.inner
            .lock()
            .map(|inner| inner.total.clone())
            .unwrap_or_default()
    }

    pub fn site_stats(&self, site: &str) -> BlockStats {
        let domain = site_of(site);
        if domain.is_empty() {
            return BlockStats::default();
        }
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.sites.get(&domain).cloned())
            .unwrap_or_default()
    }

    pub fn reset_stats(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.total = BlockStats::default();
            inner.sites.clear();
        }
    }

    pub fn engine_kind(&self) -> &'static str {
        self.inner
            .lock()
            .map(|inner| inner.engine_kind)
            .unwrap_or("basic")
    }

    /// Devuelve `true` si la petición debe bloquearse y suma al contador global y del sitio.
    pub fn should_block(
        &self,
        url: &str,
        source_url: &str,
        resource_type: &str,
        method: &str,
    ) -> bool {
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
        let site = site_of(source_url);
        if !site.is_empty() && self.is_allowlisted(&site) {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, resource_type, method) else {
            return false;
        };
        let mut inner = self.inner.lock().unwrap();
        let result = inner.engine.check_network_request(&req);
        if result.should_block() {
            inner.total.record(resource_type);
            if !site.is_empty() {
                inner
                    .sites
                    .entry(site)
                    .or_default()
                    .record(resource_type);
            }
            true
        } else {
            false
        }
    }

    /// Descarga las listas (o reutiliza la copia en caché) y cambia el motor.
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
                None => match download_lists() {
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
fn download_lists() -> Result<String, String> {
    let ads = download_list(EASYLIST_URL)?;
    let privacy = download_list(EASYPRIVACY_URL).unwrap_or_default();
    let ubo = download_list(UBO_FILTERS_URL).unwrap_or_default();
    let quick = download_list(UBO_QUICK_FIXES_URL).unwrap_or_default();
    Ok(format!("{ads}\n{privacy}\n{ubo}\n{quick}"))
}

fn cache_dir() -> std::path::PathBuf {
    crate::config::data_dir()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_and_allowlist_match_subdomains() {
        assert_eq!(
            site_of("https://www.YouTube.com:443/watch?v=1"),
            "youtube.com"
        );
        assert_eq!(site_of("not a url"), "");
        let shields = Shields::new(true);
        shields.set_allowlist(&[
            "https://www.Ejemplo.com/ruta".to_string(),
            "ejeMPlo.com".to_string(),
            "mal dominio".to_string(),
        ]);
        assert_eq!(shields.allowlist(), vec!["ejemplo.com"]);
        assert!(shields.is_allowlisted("ejemplo.com"));
        assert!(shields.is_allowlisted("sub.ejemplo.com"));
        assert!(!shields.is_allowlisted("noejemplo.com"));
        assert!(!shields.enabled_for_site("www.ejemplo.com"));
        assert!(shields.enabled_for_site("example.org"));
    }

    #[test]
    fn blocks_and_counts_per_site_and_type() {
        let shields = Shields::new(true);
        assert!(shields.should_block(
            "https://doubleclick.net/ad.js",
            "https://www.example.com/",
            "script",
            "GET"
        ));
        assert!(shields.should_block(
            "https://doubleclick.net/pixel.png",
            "https://example.com/",
            "image",
            "GET"
        ));
        assert_eq!(shields.total_blocked(), 2);
        let total = shields.total_stats();
        assert_eq!(total.by_type[0], 1);
        assert_eq!(total.by_type[1], 1);
        assert_eq!(shields.site_stats("www.example.com").total(), 2);
        assert_eq!(shields.site_stats("https://example.com/").by_type[1], 1);

        shields.set_allowlist(&["example.com".to_string()]);
        assert!(!shields.enabled_for_site("www.example.com"));
        assert!(!shields.should_block(
            "https://doubleclick.net/ad.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert_eq!(shields.total_blocked(), 2);

        shields.set_enabled(false);
        assert!(!shields.enabled_for_site("other.org"));
        shields.set_enabled(true);
        shields.reset_stats();
        assert_eq!(shields.total_blocked(), 0);
        assert_eq!(shields.site_stats("example.com").total(), 0);
    }
}
