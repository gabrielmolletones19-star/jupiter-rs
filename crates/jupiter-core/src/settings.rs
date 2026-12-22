//! Página interna de ajustes (`Ctrl+,`) y acciones que aplica.
//!
//! Es HTML autocontenido (`data:`), sin servidor ni IPC: cada opción es un enlace a
//! `https://jupiter.invalid/set?...` que el binario intercepta, actualiza la config y
//! recarga la página para reflejar el estado nuevo.
//!
//! Módulo compartido sin CEF ni estado global: recibe la config y la marca del motor
//! (`brand_tag`) para que CEF y Servo pinten la misma página con su propia etiqueta.

use crate::config::{self, Config};
use crate::html::data_url;

/// Prefijo de las acciones de ajustes (dominio `.invalid`: nunca sale a la red).
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/set?";
/// Base para formularios GET (`.../set?clave=valor` lo forma el navegador).
const ACTION_BASE: &str = "https://jupiter.invalid/set";

fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// URI `data:` de la página de ajustes para la config y la marca indicadas.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    data_url(&render_page(cfg, brand_tag))
}

/// Aplica los parámetros (`clave=valor&...`) a la config. Devuelve si cambió algo.
pub fn apply_query_to(cfg: &mut Config, query: &str) -> bool {
    let mut changed = false;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let decoded = percent_decode(value);
        let value = decoded.as_str();
        match key {
            "reset" => {
                *cfg = Config::default();
                changed = true;
            }
            "memory_saver" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.memory_saver != v {
                    cfg.memory_saver = v;
                    changed = true;
                }
            }
            "sleep_after_secs" => {
                if let Ok(n) = value.parse::<u64>() {
                    if cfg.sleep_after_secs != n {
                        cfg.sleep_after_secs = n;
                        changed = true;
                    }
                }
            }
            "min_free_mb" => {
                if let Ok(n) = value.parse::<u64>() {
                    if cfg.min_free_mb != n {
                        cfg.min_free_mb = n;
                        changed = true;
                    }
                }
            }
            "sleep_never_add" => {
                if let Some(domain) = config::normalize_domain(value) {
                    if !cfg.sleep_never.contains(&domain) {
                        cfg.sleep_never.push(domain);
                        cfg.sleep_never.sort();
                        cfg.sleep_never.dedup();
                        changed = true;
                    }
                }
            }
            "sleep_never_remove" => {
                if let Some(domain) = config::normalize_domain(value) {
                    let before = cfg.sleep_never.len();
                    cfg.sleep_never.retain(|d| d != &domain);
                    if cfg.sleep_never.len() != before {
                        changed = true;
                    }
                }
            }
            "search_engine" => {
                let v = match value {
                    "google" | "duckduckgo" | "bing" => value,
                    _ => continue,
                };
                if cfg.search_engine != v {
                    cfg.search_engine = v.to_string();
                    changed = true;
                }
            }
            "shields_enabled" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.shields_enabled != v {
                    cfg.shields_enabled = v;
                    changed = true;
                }
            }
            "show_bookmarks_bar" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.show_bookmarks_bar != v {
                    cfg.show_bookmarks_bar = v;
                    changed = true;
                }
            }
            "page_theme" => {
                if let Some(t) = config::normalize_page_theme(value) {
                    if cfg.page_theme != t {
                        cfg.page_theme = t;
                        changed = true;
                    }
                }
            }
            "accent" => {
                if let Some(a) = config::normalize_accent(value) {
                    if cfg.accent != a {
                        cfg.accent = a;
                        changed = true;
                    }
                }
            }
            "mica" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.mica != v {
                    cfg.mica = v;
                    changed = true;
                }
            }
            "weather_enabled" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.weather_enabled != v {
                    cfg.weather_enabled = v;
                    changed = true;
                }
            }
            "weather_place" => {
                let place = config::clean_place(value);
                if cfg.weather_place != place {
                    cfg.weather_place = place;
                    changed = true;
                }
            }
            _ => {}
        }
    }
    changed
}

fn opt(label: &str, active: bool, query: &str) -> String {
    let cls = if active { "opt on" } else { "opt" };
    format!("<a class=\"{cls}\" href=\"{ACTION_PREFIX}{query}\">{label}</a>")
}

fn row(title: &str, desc: &str, options: &str) -> String {
    format!(
        "<div class=\"row\"><span class=\"label\"><strong>{title}</strong><small>{desc}</small></span><span class=\"opts\">{options}</span></div>"
    )
}

const ICON_BOLT: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2.5 4.5 14H11l-1 7.5L19.5 10H13l0-7.5z"/></svg>"#;
const ICON_GLOBE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.6 2.3 4 5.2 4 8.5s-1.4 6.2-4 8.5c-2.6-2.3-4-5.2-4-8.5s1.4-6.2 4-8.5z"/></svg>"#;
const ICON_SHIELD: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3 20 6v6c0 5-3.3 8.2-8 10-4.7-1.8-8-5-8-10V6l8-3z"/><path d="m9 12 2 2 4-4"/></svg>"#;
const ICON_PALETTE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.2a8.8 8.8 0 1 0 0 17.6c1.5 0 2.3-.9 2.3-2 0-1-.7-1.8-.7-2.7 0-.9.7-1.6 1.8-1.6h1.8c2.1 0 3.6-1.4 3.6-3.6C20.8 6.2 16.8 3.2 12 3.2z"/><circle cx="7.7" cy="10.2" r="1.1" fill="currentColor" stroke="none"/><circle cx="10.5" cy="6.8" r="1.1" fill="currentColor" stroke="none"/><circle cx="14.7" cy="7.1" r="1.1" fill="currentColor" stroke="none"/><circle cx="17.2" cy="10.3" r="1.1" fill="currentColor" stroke="none"/></svg>"#;
const ICON_CLOUD: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 16.5a4 4 0 0 1 .5-8 5.5 5.5 0 0 1 10.5 1.4A3.3 3.3 0 0 1 17.2 16.5H7z"/><path d="M8 19.8h8"/></svg>"#;

fn card(icon: &str, title: &str, body: &str) -> String {
    format!(
        "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{icon}</span><h2>{title}</h2></div>{body}</section>"
    )
}

const PAGE_STYLE: &str = r#"
.shell{max-width:920px}
.card{padding:20px 22px;margin-bottom:14px}
.card-head{display:flex;align-items:center;gap:12px;margin-bottom:4px}
.card-icon{width:36px;height:36px;border-radius:12px;display:grid;place-items:center;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);flex:0 0 auto}
.card-icon svg{width:18px;height:18px}
h2{margin:0;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#c9cfdd;font-weight:750}
.row{display:flex;align-items:center;justify-content:space-between;gap:18px;padding:14px 0;border-top:1px solid rgba(255,255,255,.06);flex-wrap:wrap}
.card-head + .row{border-top:none;margin-top:8px}
.label{display:flex;flex-direction:column;gap:2px;min-width:210px;flex:1}
.label strong{font-size:14px;font-weight:650;color:var(--text-strong)}
.label small{font-size:12px;color:var(--muted)}
.opts{display:flex;gap:6px;flex-wrap:wrap}
.opt{display:inline-block;padding:7px 12px;border-radius:10px;font-size:12px;font-weight:650;text-decoration:none;color:var(--muted);background:rgba(255,255,255,.04);border:1px solid var(--border);transition:color .15s,border-color .15s,background .15s}
.opt:hover{color:#fff;border-color:rgba(var(--accent-rgb),.55);background:rgba(var(--accent-rgb),.09)}
.opt.on{color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));border-color:transparent;box-shadow:0 5px 16px rgba(var(--accent-rgb),.24)}
.chips{display:flex;gap:6px;flex-wrap:wrap;max-width:430px}
.chip{display:inline-flex;align-items:center;gap:6px;padding:5px 9px;border-radius:999px;font-size:11.5px;font-weight:650;color:#c9cfdd;background:rgba(255,255,255,.045);border:1px solid var(--border);text-decoration:none}
.chip:hover{color:#fff;border-color:rgba(255,107,107,.5);background:rgba(255,107,107,.12)}
.note{color:var(--muted);font-size:12px}
.never-form{display:flex;gap:8px;flex-wrap:wrap;padding:12px 0 2px;border-top:1px solid rgba(255,255,255,.06)}
.never-form input{flex:1;min-width:200px;height:36px;border-radius:10px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:12.5px;padding:0 11px;outline:none}
.never-form input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16)}
.never-form button{height:36px;padding:0 13px;border-radius:10px;border:1px solid transparent;font-size:12px;font-weight:700;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));cursor:pointer}
.footer{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;margin-top:18px}
.reset{display:inline-flex;align-items:center;gap:8px;padding:9px 14px;border-radius:11px;font-size:12.5px;font-weight:650;text-decoration:none;color:#ffd8a1;background:rgba(255,210,138,.08);border:1px solid rgba(255,210,138,.24);transition:background .15s,border-color .15s}
.reset:hover{background:rgba(255,210,138,.14);border-color:rgba(255,210,138,.45)}
.upd{display:inline-flex;align-items:center;gap:8px;padding:9px 14px;border-radius:11px;font-size:12.5px;font-weight:650;text-decoration:none;color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border:1px solid rgba(var(--accent-rgb),.30);transition:background .15s,border-color .15s}
.upd:hover{background:rgba(var(--accent-rgb),.16);border-color:rgba(var(--accent-rgb),.5)}
.foot-actions{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.hint{color:var(--muted);font-size:12px;margin:0}
kbd{font:inherit;font-size:11px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid var(--border)}
"#;

/// Genera el HTML de ajustes a partir de la config y la marca del motor (función pura para pruebas).
pub fn render_page(cfg: &Config, brand_tag: &str) -> String {
    let mut html = String::with_capacity(4096);
    html.push_str(&crate::page_theme::page_start_config(
        "Ajustes",
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">Preferencias</p><h1>Ajustes</h1><p class=\"subtitle\">Los cambios se aplican al instante y se guardan en config.txt.</p></div></header>");

    let mut memory = String::new();
    memory.push_str(&row(
        "Ahorro de memoria",
        "Dormir pestañas inactivas para liberar RAM",
        &format!(
            "{}{}",
            opt("Activado", cfg.memory_saver, "memory_saver=1"),
            opt("Desactivado", !cfg.memory_saver, "memory_saver=0")
        ),
    ));
    let secs = [(60, "1 min"), (300, "5 min"), (900, "15 min"), (1800, "30 min"), (0, "Nunca")];
    let sleep_opts: String = secs
        .iter()
        .map(|(n, label)| opt(label, cfg.sleep_after_secs == *n, &format!("sleep_after_secs={n}")))
        .collect();
    memory.push_str(&row(
        "Dormir tras inactividad",
        "Tiempo sin usarse antes de paginar a disco",
        &sleep_opts,
    ));
    let ram = [(0, "No"), (256, "256 MB"), (512, "512 MB"), (1024, "1 GB"), (2048, "2 GB")];
    let ram_opts: String = ram
        .iter()
        .map(|(n, label)| opt(label, cfg.min_free_mb == *n, &format!("min_free_mb={n}")))
        .collect();
    memory.push_str(&row(
        "Dormir si la RAM libre baja de",
        "Umbral de presión de memoria (política LRU)",
        &ram_opts,
    ));
    let never_chips = if cfg.sleep_never.is_empty() {
        "<span class=\"note\">Ninguno: Memory Saver puede dormir cualquier sitio.</span>"
            .to_string()
    } else {
        cfg.sleep_never
            .iter()
            .map(|domain| {
                let d = escape_html(domain);
                format!(
                    "<a class=\"chip\" href=\"{ACTION_PREFIX}sleep_never_remove={d}\" title=\"Quitar de dominios que nunca se duermen\">{d} ×</a>"
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    memory.push_str(&format!(
        "<div class=\"row\"><span class=\"label\"><strong>Sitios que nunca se duermen</strong><small>Dominios y subdominios exentos del sueño automático (sleep_never)</small></span><span class=\"chips\">{never_chips}</span></div><form class=\"never-form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"text\" name=\"sleep_never_add\" placeholder=\"ejemplo.com\" autocomplete=\"off\" aria-label=\"Añadir dominio a sleep_never\"><button type=\"submit\">Añadir sitio</button></form>"
    ));
    html.push_str(&card(ICON_BOLT, "Memory Saver", &memory));

    let mut nav = String::new();
    let engines = [("google", "Google"), ("duckduckgo", "DuckDuckGo"), ("bing", "Bing")];
    let engine_opts: String = engines
        .iter()
        .map(|(id, label)| opt(label, cfg.search_engine == *id, &format!("search_engine={id}")))
        .collect();
    nav.push_str(&row(
        "Buscador de la barra",
        "Motor usado desde la dirección o la nueva pestaña",
        &engine_opts,
    ));
    nav.push_str(&row(
        "Barra de marcadores",
        "Mostrar chips debajo de la barra (Ctrl+Mayús+B)",
        &format!(
            "{}{}",
            opt("Mostrar", cfg.show_bookmarks_bar, "show_bookmarks_bar=1"),
            opt("Ocultar", !cfg.show_bookmarks_bar, "show_bookmarks_bar=0")
        ),
    ));
    html.push_str(&card(ICON_GLOBE, "Navegación", &nav));

    let mut weather = String::new();
    weather.push_str(&row(
        "Clima en el inicio (opcional)",
        "Widget con Open-Meteo: solo hace peticiones a la red si lo activas",
        &format!(
            "{}{}",
            opt("Activado", cfg.weather_enabled, "weather_enabled=1"),
            opt("Desactivado", !cfg.weather_enabled, "weather_enabled=0")
        ),
    ));
    let place_value = escape_html(&cfg.weather_place);
    let place_status = if cfg.weather_place.is_empty() {
        "<span class=\"note\">Sin ciudad configurada.</span>".to_string()
    } else {
        format!("<span class=\"chip\">{place_value}</span>")
    };
    weather.push_str(&format!(
        "<div class=\"row\"><span class=\"label\"><strong>Ciudad del clima</strong><small>Se usa en el widget del inicio (p. ej. Madrid, Caracas, Buenos Aires)</small></span><span class=\"chips\">{place_status}</span></div><form class=\"never-form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"text\" name=\"weather_place\" value=\"{place_value}\" placeholder=\"Ciudad\" autocomplete=\"off\" maxlength=\"64\" aria-label=\"Ciudad para el clima\"><button type=\"submit\">Guardar ciudad</button></form>"
    ));
    html.push_str(&card(ICON_CLOUD, "Clima", &weather));

    let mut look = String::new();
    let accent_opts: String = crate::page_theme::ACCENTS
        .iter()
        .map(|a| opt(a.label, cfg.accent == a.id, &format!("accent={}", a.id)))
        .collect();
    look.push_str(&row(
        "Acento de la interfaz",
        "Color de acentos, botones y detalles de la barra",
        &accent_opts,
    ));
    let bg_opts: String = crate::page_theme::BACKGROUNDS
        .iter()
        .map(|b| opt(b.label, cfg.page_theme == b.id, &format!("page_theme={}", b.id)))
        .collect();
    look.push_str(&row(
        "Fondo de páginas internas",
        "Aurora, negro OLED, océano o atardecer",
        &bg_opts,
    ));
    look.push_str(&row(
        "Mica en el marco (Windows 11)",
        "Fondo translúcido del sistema (experimental, solo Windows 11; DWM lo acepta, la vista web lo tapa)",
        &format!(
            "{}{}",
            opt("Activado", cfg.mica, "mica=1"),
            opt("Desactivado", !cfg.mica, "mica=0")
        ),
    ));
    if !cfg.theme_override.is_empty() {
        look.push_str(
            "<div class=\"row\"><span class=\"label\"><strong>Tema personalizado</strong><small>theme.conf en la carpeta de datos sobrescribe colores (accent, accent_2, accent_text, bg; #RRGGBB)</small></span><span class=\"chips\"><span class=\"chip\">theme.conf</span></span></div>",
        );
    }
    html.push_str(&card(ICON_PALETTE, "Apariencia", &look));

    let shields = row(
        "Bloqueo de anuncios y rastreadores",
        "EasyList, EasyPrivacy y filtros de YouTube · excepciones desde el botón Escudos",
        &format!(
            "{}{}",
            opt("Activados", cfg.shields_enabled, "shields_enabled=1"),
            opt("Desactivados", !cfg.shields_enabled, "shields_enabled=0")
        ),
    );
    html.push_str(&card(ICON_SHIELD, "Escudos", &shields));

    html.push_str("<div class=\"footer\"><p class=\"hint\"><kbd>Ctrl</kbd> + <kbd>,</kbd> abre esta página desde cualquier pestaña. Los cambios se guardan en <kbd>config.txt</kbd>.</p><span class=\"foot-actions\"><a class=\"upd\" href=\"");
    html.push_str(crate::passwords::ACTION_BASE);
    html.push_str("\">Contraseñas</a><a class=\"upd\" href=\"");
    html.push_str(crate::profiles::ACTION_BASE);
    html.push_str("\">Perfiles</a><a class=\"upd\" href=\"");
    html.push_str(crate::update::OPEN_URL);
    html.push_str("\">Actualizaciones</a><a class=\"reset\" href=\"");
    html.push_str(ACTION_PREFIX);
    html.push_str("reset=1\">Restablecer ajustes</a></span></div>");
    html.push_str("</main></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_updates_valid_fields_only() {
        let mut cfg = Config::default();
        assert!(apply_query_to(
            &mut cfg,
            "memory_saver=0&search_engine=bing&min_free_mb=1024&accent=amber&page_theme=ocean&mica=1"
        ));
        assert!(!cfg.memory_saver);
        assert_eq!(cfg.search_engine, "bing");
        assert_eq!(cfg.min_free_mb, 1024);
        assert_eq!(cfg.accent, "amber");
        assert_eq!(cfg.page_theme, "ocean");
        assert!(cfg.mica);
        assert!(apply_query_to(
            &mut cfg,
            "weather_enabled=1&weather_place=San%20Jos%C3%A9%20de%20Costa%20Rica"
        ));
        assert!(cfg.weather_enabled);
        assert_eq!(cfg.weather_place, "San José de Costa Rica");
        assert!(!apply_query_to(
            &mut cfg,
            "weather_enabled=1&weather_place=San+Jos%C3%A9+de+Costa+Rica"
        ));
        assert!(apply_query_to(&mut cfg, "weather_place=  Bogot%C3%A1\t"));
        assert_eq!(cfg.weather_place, "Bogotá");
        assert!(!apply_query_to(
            &mut cfg,
            "search_engine=yahoo&min_free_mb=x&accent=neon&page_theme=neon&nada=1"
        ));
        assert_eq!(cfg.search_engine, "bing");
        assert_eq!(cfg.min_free_mb, 1024);
        assert_eq!(cfg.accent, "amber");
        assert_eq!(cfg.page_theme, "ocean");

        assert!(apply_query_to(
            &mut cfg,
            "sleep_never_add=https%3A%2F%2Fwww.Banco.es%2Fapp&sleep_never_add=example.com"
        ));
        assert_eq!(cfg.sleep_never, vec!["banco.es", "example.com"]);
        assert!(!apply_query_to(&mut cfg, "sleep_never_add=banco.es"));
        assert!(apply_query_to(&mut cfg, "sleep_never_remove=banco.es"));
        assert_eq!(cfg.sleep_never, vec!["example.com"]);
        assert!(!apply_query_to(&mut cfg, "sleep_never_remove=no-existe.com"));
    }

    #[test]
    fn reset_restores_defaults() {
        let mut cfg = Config::default();
        cfg.memory_saver = false;
        cfg.page_theme = "black".to_string();
        cfg.accent = "rose".to_string();
        cfg.mica = true;
        cfg.sleep_never = vec!["example.com".to_string()];
        assert!(apply_query_to(&mut cfg, "reset=1"));
        assert!(cfg.memory_saver);
        assert_eq!(cfg.page_theme, "aurora");
        assert_eq!(cfg.accent, "violet");
        assert!(!cfg.mica);
        assert!(cfg.sleep_never.is_empty());
    }

    #[test]
    fn page_marks_active_options_and_escapes_nothing_dynamic() {
        let mut cfg = Config::default();
        cfg.page_theme = "black".to_string();
        cfg.accent = "rose".to_string();
        cfg.search_engine = "duckduckgo".to_string();
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?page_theme=black\""));
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?accent=rose\""));
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?search_engine=duckduckgo\""));
        assert!(html.contains("reset=1"));
        assert!(html.contains("href=\"https://jupiter.invalid/update\">Actualizaciones</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/passwords\">Contraseñas</a>"));
        assert!(html.contains("href=\"https://jupiter.invalid/profiles\">Perfiles</a>"));
        assert!(html.contains("Memory Saver"));
        assert!(html.contains("Sitios que nunca se duermen"));
        assert!(html.contains("name=\"sleep_never_add\""));
        assert!(html.contains("action=\"https://jupiter.invalid/set\""));
        assert!(html.contains("Mica"));
        assert!(html.contains("Clima en el inicio"));
        assert!(html.contains("name=\"weather_place\""));
        assert!(html.contains("weather_enabled=1"));
        assert!(html.contains("Sin ciudad configurada"));
        assert!(html.contains("--accent:#e65c8e"));
        assert!(html.contains("--bg:#050608"));
        assert!(!html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?page_theme=aurora\""));
        assert!(!html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?accent=violet\""));
    }

    #[test]
    fn page_shows_theme_conf_note_when_override_active() {
        let mut cfg = Config::default();
        assert!(!render_page(&cfg, "Rust · CEF").contains("Tema personalizado"));
        cfg.theme_override = crate::page_theme::parse_theme_override("accent=#ff7a1a\n");
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("Tema personalizado"));
        assert!(html.contains("theme.conf"));
    }

    #[test]
    fn page_shows_weather_place_escaped() {
        let mut cfg = Config::default();
        cfg.weather_enabled = true;
        cfg.weather_place = "<x> & \"y\"".to_string();
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("value=\"&lt;x&gt; &amp; &quot;y&quot;\""));
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?weather_enabled=1\""));
        assert!(!html.contains("value=\"<x>"));
    }

    #[test]
    fn page_shows_sleep_never_chips_escaped() {
        let mut cfg = Config::default();
        cfg.sleep_never = vec!["<x>.com".to_string(), "banco.es".to_string()];
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("sleep_never_remove=&lt;x&gt;.com"));
        assert!(html.contains("sleep_never_remove=banco.es"));
        assert!(!html.contains("<x>.com"));
    }

    #[test]
    fn page_brand_is_parameterizable() {
        let mut cfg = Config::default();
        cfg.sleep_never = vec!["example.com".to_string()];
        let servo = render_page(&cfg, "Servo");
        assert!(servo.contains("Servo"));
        assert!(!servo.contains("Rust · CEF"));
        assert!(servo.contains("sleep_never_remove=example.com"));
        assert!(servo.contains("Memory Saver"));
        let cef = render_page(&cfg, "Rust · CEF");
        assert!(cef.contains("Rust · CEF"));
    }
}
