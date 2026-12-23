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
/// Acción que abre el diálogo nativo para exportar los ajustes a un archivo.
pub const EXPORT_URL: &str = "https://jupiter.invalid/settings/export";
/// Acción que abre el diálogo nativo para importar ajustes desde un archivo.
pub const IMPORT_URL: &str = "https://jupiter.invalid/settings/import";

/// Claves de `config.txt` reconocidas por [`config::parse_config`].
const KNOWN_CONFIG_KEYS: &[&str] = &[
    "memory_saver",
    "sleep_after_secs",
    "min_free_mb",
    "sleep_never",
    "show_bookmarks_bar",
    "status_buttons",
    "search_engine",
    "shields_enabled",
    "shields_allowlist",
    "cosmetic_filters",
    "scriptlets",
    "cookie_notices",
    "accent",
    "page_theme",
    "theme_preset",
    "mica",
    "weather_enabled",
    "weather_place",
    "https_only",
    "language",
];

/// Valida y parsea un `config.txt` importado (función pura). Rechaza archivos enormes,
/// texto no estructurado como `clave=valor` o sin ninguna clave conocida de Jupiter.
pub fn parse_import_text(text: &str) -> Result<Config, String> {
    if text.len() > 32 * 1024 {
        return Err("El archivo es demasiado grande (máximo 32 KB).".to_string());
    }
    if text.contains('\0') {
        return Err("El archivo no es un config.txt de texto válido.".to_string());
    }
    let mut known = 0usize;
    let mut keys = 0usize;
    for (idx, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, _)) = line.split_once('=') else {
            return Err(format!(
                "Línea {} no válida en config.txt (se esperaba clave=valor).",
                idx + 1
            ));
        };
        keys += 1;
        if KNOWN_CONFIG_KEYS.contains(&key.trim()) {
            known += 1;
        }
    }
    if keys == 0 || known == 0 {
        return Err("El archivo no parece un config.txt de Jupiter (sin claves conocidas).".to_string());
    }
    Ok(config::parse_config(text))
}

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

/// Escribe la configuración en `path` como `config.txt` exportado.
pub fn write_export_file(path: &std::path::Path, cfg: &Config) -> Result<(), String> {
    std::fs::write(path, config::format_config(cfg))
        .map_err(|e| format!("No se pudieron exportar los ajustes: {e}"))
}

/// Lee y valida un `config.txt` importado desde `path` (máximo 32 KB).
pub fn read_import_file(path: &std::path::Path) -> Result<Config, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    if meta.len() > 32 * 1024 {
        return Err("El archivo es demasiado grande (máximo 32 KB).".to_string());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    parse_import_text(&text)
}

/// URI `data:` de la página de ajustes para la config y la marca indicadas.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    data_url(&render_page(cfg, brand_tag))
}

/// URI `data:` de la página de ajustes con un aviso opcional (p. ej. exportar/importar).
pub fn page_url_with_notice(cfg: &Config, brand_tag: &str, notice: Option<&str>) -> String {
    data_url(&render_page_with_notice(cfg, brand_tag, notice))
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
                if let Ok(n) = value.parse::<u64>()
                    && cfg.sleep_after_secs != n {
                        cfg.sleep_after_secs = n;
                        changed = true;
                    }
            }
            "min_free_mb" => {
                if let Ok(n) = value.parse::<u64>()
                    && cfg.min_free_mb != n {
                        cfg.min_free_mb = n;
                        changed = true;
                    }
            }
            "sleep_never_add" => {
                if let Some(domain) = config::normalize_domain(value)
                    && !cfg.sleep_never.contains(&domain) {
                        cfg.sleep_never.push(domain);
                        cfg.sleep_never.sort();
                        cfg.sleep_never.dedup();
                        changed = true;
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
            "status_buttons" => {
                if let Some(mode) = config::normalize_status_buttons(value)
                    && cfg.status_buttons != mode
                {
                    cfg.status_buttons = mode;
                    changed = true;
                }
            }
            "page_theme" => {
                if let Some(t) = config::normalize_page_theme(value)
                    && cfg.page_theme != t {
                        cfg.page_theme = t;
                        changed = true;
                    }
            }
            "theme_preset" => {
                if let Some(p) = config::normalize_theme_preset(value)
                    && cfg.theme_preset != p {
                        cfg.theme_preset = p;
                        changed = true;
                    }
            }
            "accent" => {
                if let Some(a) = config::normalize_accent(value)
                    && cfg.accent != a {
                        cfg.accent = a;
                        changed = true;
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
            "https_only" => {
                let v = matches!(value, "1" | "true" | "on");
                if cfg.https_only != v {
                    cfg.https_only = v;
                    changed = true;
                }
            }
            "language" => {
                if let Some(lang) = crate::i18n::normalize_preference(value)
                    && !cfg.language.eq_ignore_ascii_case(&lang) {
                        cfg.language = lang;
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
const ICON_THEMES: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="3.5" y="3.5" width="7" height="7" rx="1.8"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.8"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.8"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.8"/></svg>"#;

const ICON_PRIVACY: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.2 5 6v5.6c0 4.2 2.9 7.4 7 9.2 4.1-1.8 7-5 7-9.2V6l-7-2.8Z"/><path d="m9.2 12 2 2 3.6-3.8"/></svg>"#;

fn card(icon: &str, title: &str, body: &str) -> String {
    format!(
        "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{icon}</span><h2>{title}</h2></div>{body}</section>"
    )
}

/// Miniatura ligera de ventana/página para las tarjetas de temas (sin imágenes ni red).
const THEME_MINI: &str = r#"<span class="theme-mini"><span class="theme-mini-bar"><i></i><i></i><i></i></span><span class="theme-mini-body"><span class="theme-mini-title"></span><span class="theme-mini-line"></span><span class="theme-mini-line short"></span><span class="theme-mini-pill"></span></span></span>"#;

const PAGE_STYLE: &str = r#"
.shell{max-width:920px}
.card{padding:18px 20px;margin-bottom:12px}
.card-head{display:flex;align-items:center;gap:10px;margin-bottom:4px}
.card-icon{width:30px;height:30px;border-radius:8px;display:grid;place-items:center;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.24);flex:0 0 auto}
.card-icon svg{width:16px;height:16px}
h2{margin:0;font-size:12px;letter-spacing:.09em;text-transform:uppercase;color:var(--muted);font-weight:700}
.row{display:flex;align-items:center;justify-content:space-between;gap:18px;padding:13px 0;border-top:1px solid var(--border);flex-wrap:wrap}
.card-head + .row{border-top:none;margin-top:6px}
.label{display:flex;flex-direction:column;gap:2px;min-width:210px;flex:1}
.label strong{font-size:13.5px;font-weight:600;color:var(--text-strong)}
.label small{font-size:12px;color:var(--muted)}
.opts{display:flex;gap:6px;flex-wrap:wrap}
.opt{display:inline-block;padding:6px 11px;border-radius:8px;font-size:12px;font-weight:600;text-decoration:none;color:var(--muted);background:transparent;border:1px solid var(--border);transition:color .15s,border-color .15s,background .15s}
.opt:hover{color:var(--text-strong);border-color:var(--border-strong);background:var(--surface-2)}
.opt.on{color:var(--accent-contrast);background:var(--accent);border-color:transparent;box-shadow:none}
.chips{display:flex;gap:6px;flex-wrap:wrap;max-width:430px}
.chip{display:inline-flex;align-items:center;gap:6px;padding:4px 9px;border-radius:7px;font-size:11.5px;font-weight:600;color:var(--text);background:var(--surface-2);border:1px solid var(--border);text-decoration:none}
.chip:hover{color:var(--danger);border-color:rgba(224,138,128,.5);background:rgba(224,138,128,.10)}
.note{color:var(--muted);font-size:12px}
.never-form{display:flex;gap:8px;flex-wrap:wrap;padding:12px 0 2px;border-top:1px solid var(--border)}
.never-form input{flex:1;min-width:200px;height:36px;border-radius:8px;border:1px solid var(--border);background:var(--surface);color:var(--text-strong);font-size:12.5px;padding:0 10px;outline:none}
.never-form input:focus{border-color:var(--accent);box-shadow:0 0 0 3px rgba(var(--accent-rgb),.14)}
.never-form button{height:36px;padding:0 13px;border-radius:8px;border:1px solid transparent;font-size:12px;font-weight:700;color:var(--accent-contrast);background:var(--accent);cursor:pointer}
.footer{display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;margin-top:18px}
.reset{display:inline-flex;align-items:center;gap:8px;padding:8px 12px;border-radius:8px;font-size:12.5px;font-weight:600;text-decoration:none;color:var(--warning);background:transparent;border:1px solid rgba(226,180,111,.30);transition:background .15s,border-color .15s}
.reset:hover{background:rgba(226,180,111,.10);border-color:rgba(226,180,111,.5)}
.upd{display:inline-flex;align-items:center;gap:8px;padding:8px 12px;border-radius:8px;font-size:12.5px;font-weight:600;text-decoration:none;color:var(--accent-text);background:transparent;border:1px solid rgba(var(--accent-rgb),.30);transition:background .15s,border-color .15s}
.upd:hover{background:rgba(var(--accent-rgb),.10);border-color:rgba(var(--accent-rgb),.5)}
.foot-actions{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:9px;border:1px solid rgba(142,199,164,.28);background:rgba(142,199,164,.08);color:var(--success);font-size:12.5px;font-weight:600}
.hint{color:var(--muted);font-size:12px;margin:0}
kbd{font:inherit;font-size:11px;font-weight:650;color:var(--text);padding:2px 6px;border-radius:5px;background:var(--surface-2);border:1px solid var(--border)}
.theme-note{color:var(--muted);font-size:12px;margin:8px 0 0}
.theme-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(238px,1fr));gap:10px;padding-top:12px}
.theme-card{display:flex;align-items:center;gap:11px;padding:9px 10px;border-radius:10px;border:1px solid var(--border);background:var(--surface);text-decoration:none;color:var(--text);transition:border-color .15s,background .15s}
.theme-card:hover{border-color:var(--border-strong);background:var(--surface-2)}
.theme-card.on{border-color:rgba(var(--accent-rgb),.65);background:rgba(var(--accent-rgb),.08);box-shadow:none}
.theme-swatch{position:relative;width:84px;height:58px;border-radius:9px;flex:0 0 auto;border:1px solid var(--border-strong);overflow:hidden;background:var(--sw-bg)}
.theme-swatch.none{--sw-accent:var(--accent);--sw-accent-2:var(--accent-2);--sw-bg:var(--bg);--sw-text:var(--accent-text)}
.theme-mini{position:absolute;left:7px;right:7px;top:8px;bottom:-5px;display:flex;flex-direction:column;border-radius:6px 6px 0 0;overflow:hidden;border:1px solid color-mix(in srgb,var(--sw-text) 20%,transparent);background:color-mix(in srgb,var(--sw-bg) 88%,var(--sw-text) 12%);box-shadow:none}
.theme-mini-bar{display:flex;align-items:center;gap:3px;height:11px;padding:0 5px;flex:0 0 auto;background:color-mix(in srgb,var(--sw-bg) 78%,var(--sw-text) 22%)}
.theme-mini-bar i{display:block;width:3px;height:3px;border-radius:50%;background:color-mix(in srgb,var(--sw-text) 50%,transparent)}
.theme-mini-bar i:first-child{background:var(--sw-accent)}
.theme-mini-body{display:flex;flex-direction:column;gap:3px;padding:5px 6px 0;flex:1}
.theme-mini-title{display:block;width:52%;height:4px;border-radius:999px;background:var(--sw-accent)}
.theme-mini-line{display:block;width:92%;height:3px;border-radius:999px;background:color-mix(in srgb,var(--sw-text) 38%,transparent)}
.theme-mini-line.short{width:64%}
.theme-mini-pill{display:block;width:32px;height:8px;margin-top:1px;border-radius:4px;background:var(--sw-accent)}
.theme-meta{display:flex;flex-direction:column;gap:1px;min-width:0;flex:1}
.theme-meta strong{font-size:12.5px;font-weight:650;color:var(--text-strong)}
.theme-meta small{font-size:10.8px;line-height:1.3;color:var(--muted);display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}
.theme-card.on .theme-meta strong{color:var(--accent-text)}
"#;

/// Texto localizado de un preset de tema (`theme.<id>.name` / `theme.<id>.description`),
/// con el nombre/descripción del JSON embebido como respaldo.
fn preset_text(
    lang: crate::i18n::Lang,
    preset: &crate::page_theme::ThemePreset,
    field: &str,
) -> String {
    let key = format!("theme.{}.{}", preset.id, field);
    if let Some(value) = crate::i18n::lookup(lang, &key) {
        return value.to_string();
    }
    if field == "name" {
        preset.name.clone()
    } else {
        preset.description.clone()
    }
}

/// Genera el HTML de ajustes a partir de la config y la marca del motor (función pura para pruebas).
pub fn render_page(cfg: &Config, brand_tag: &str) -> String {
    render_page_with_notice(cfg, brand_tag, None)
}

/// Secciones de la página de Ajustes (barra lateral).
pub const SECTIONS: &[&str] = &[
    "inicio",
    "apariencia",
    "navegacion",
    "memoria",
    "escudos",
    "privacidad",
    "idioma",
];

/// Normaliza el nombre de una sección de Ajustes (`#view=...`). Devuelve `None` si no es
/// una sección conocida.
pub fn normalize_section(value: &str) -> Option<&'static str> {
    let v = value.trim().to_ascii_lowercase();
    SECTIONS.iter().copied().find(|s| *s == v)
}

const ICON_HOME: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 10.5 12 3.8l8 6.7V20a1 1 0 0 1-1 1h-5v-6h-4v6H5a1 1 0 0 1-1-1v-9.5z"/></svg>"#;
const ICON_LANGUAGE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.6 2.3 4 5.2 4 8.5s-1.4 6.2-4 8.5c-2.6-2.3-4-5.2-4-8.5s1.4-6.2 4-8.5z"/></svg>"#;
const ICON_SEARCH_S: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="6.5"/><path d="m20 20-3.6-3.6"/></svg>"#;

const SETTINGS_LAYOUT_CSS: &str = r#"
[hidden]{display:none!important}
body.settings{min-height:100vh;margin:0}
.set-shell{display:flex;min-height:100vh;align-items:stretch}
.set-side{width:240px;flex:0 0 240px;box-sizing:border-box;padding:20px 12px 16px;background:var(--surface);border-right:1px solid var(--border);display:flex;flex-direction:column;gap:4px;position:sticky;top:0;align-self:flex-start;min-height:100vh}
.set-brand{display:flex;align-items:center;gap:9px;padding:2px 10px 12px;color:var(--text-strong);font-size:13.5px}
.set-brand .tag{font-size:10px;padding:2px 7px;border-radius:5px;border:1px solid var(--border);color:var(--muted)}
.set-brand .orb{width:18px;height:18px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#e7b48c,#b86d48 58%,#7d4528);box-shadow:none}
.set-side .eyebrow{margin:6px 10px 0;font-size:10px;letter-spacing:.14em;text-transform:uppercase;color:var(--muted);font-weight:700}
.set-side h1{margin:2px 10px 14px;font-size:21px;letter-spacing:-.02em;color:var(--text-strong);font-weight:700}
.set-nav{display:flex;flex-direction:column;gap:2px}
.set-tab{appearance:none;display:flex;align-items:center;gap:10px;width:100%;text-align:left;border:0;background:transparent;color:var(--muted);font:inherit;font-size:13px;font-weight:600;padding:9px 10px;border-radius:8px;cursor:pointer;transition:background .15s,color .15s}
.set-tab:hover{background:var(--surface-2);color:var(--text-strong)}
.set-tab.on{background:rgba(var(--accent-rgb),.12);color:var(--accent-text)}
.set-tab:focus-visible{outline:2px solid var(--accent-text);outline-offset:1px}
.set-tab .ico{display:grid;place-items:center;width:18px;height:18px;flex:0 0 auto}
.set-tab .ico svg{width:16px;height:16px}
.set-main{flex:1;min-width:0;box-sizing:border-box;padding:22px clamp(16px,3.4vw,54px) 44px}
.set-top{max-width:860px;margin:0 auto 16px}
.set-search{position:relative;display:flex;align-items:center;width:100%}
.set-search svg{position:absolute;left:13px;width:16px;height:16px;color:var(--muted);pointer-events:none}
.set-search input{appearance:none;width:100%;height:42px;box-sizing:border-box;padding:0 14px 0 38px;border-radius:9px;border:1px solid var(--border);background:var(--surface);color:var(--text-strong);font:inherit;font-size:13.5px;outline:none;transition:border-color .15s}
.set-search input::placeholder{color:var(--faint)}
.set-search input:focus{border-color:var(--accent);box-shadow:0 0 0 3px rgba(var(--accent-rgb),.14)}
.set-content{max-width:860px;margin:0 auto}
.set-section .card{margin-bottom:12px}
.set-section .card-head{margin-top:12px}
.set-hint{margin:14px 4px 0}
.set-no-results{padding:26px 6px;color:var(--muted);font-size:13px}
@media (max-width:840px){
.set-shell{flex-direction:column}
.set-side{width:auto;flex:none;min-height:0;position:static;border-right:0;border-bottom:1px solid var(--border);padding:14px 12px 10px}
.set-side h1{font-size:19px;margin:0 8px 8px}
.set-side .eyebrow{margin:2px 8px 0}
.set-brand{padding:0 8px 6px}
.set-nav{flex-direction:row;overflow-x:auto;gap:4px;padding:2px 2px 4px}
.set-tab{width:auto;white-space:nowrap;padding:8px 10px}
.set-main{padding:14px 12px 30px}
}
"#;

const SETTINGS_SCRIPT: &str = r#"
(function () {
  'use strict';
  var T = window.__JUPITER_I18N || {};
  var tabs = Array.prototype.slice.call(document.querySelectorAll('.set-tab'));
  var sections = Array.prototype.slice.call(document.querySelectorAll('.set-section'));
  var search = document.getElementById('set-search');
  var noResults = document.getElementById('set-no-results');
  var active = document.body.getAttribute('data-section') || 'inicio';
  function norm(s) {
    return (s || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  }
  function restoreItems() {
    Array.prototype.slice.call(document.querySelectorAll('.set-section .row, .set-section .theme-card')).forEach(function (el) {
      el.hidden = false;
    });
    Array.prototype.slice.call(document.querySelectorAll('.set-section .never-form')).forEach(function (f) {
      f.hidden = false;
    });
  }
  function setTab(name) {
    active = name;
    document.body.setAttribute('data-section', name);
    tabs.forEach(function (t) { t.classList.toggle('on', t.getAttribute('data-tab') === name); });
    sections.forEach(function (s) { s.hidden = s.getAttribute('data-section') !== name; });
    if (search) search.value = '';
    restoreItems();
    if (noResults) noResults.hidden = true;
  }
  function applySearch() {
    var tokens = norm(search.value.trim()).split(/\s+/).filter(Boolean);
    if (!tokens.length) {
      setTab(active);
      return;
    }
    tabs.forEach(function (t) { t.classList.remove('on'); });
    var anyMatch = false;
    sections.forEach(function (s) {
      var local = Array.prototype.slice.call(s.querySelectorAll('.row, .theme-card'));
      var visibleHere = false;
      local.forEach(function (el) {
        var hay = norm(el.textContent || '');
        var hit = tokens.every(function (t) { return hay.indexOf(t) !== -1; });
        el.hidden = !hit;
        if (hit) visibleHere = true;
      });
      Array.prototype.slice.call(s.querySelectorAll('.never-form')).forEach(function (f) {
        var card = f.closest('.card');
        var any = card && Array.prototype.slice.call(card.querySelectorAll('.row')).some(function (r) { return !r.hidden; });
        f.hidden = !any;
      });
      s.hidden = !visibleHere;
      if (visibleHere) anyMatch = true;
    });
    if (noResults) noResults.hidden = anyMatch;
  }
  tabs.forEach(function (t) {
    t.addEventListener('click', function () { setTab(t.getAttribute('data-tab')); });
  });
  if (search) search.addEventListener('input', applySearch);
  document.addEventListener('click', function (ev) {
    var a = ev.target && ev.target.closest ? ev.target.closest('a[href^="https://jupiter.invalid/set"]') : null;
    if (!a) return;
    var href = a.getAttribute('href') || '';
    if (href.indexOf('#') === -1) a.setAttribute('href', href + '#view=' + encodeURIComponent(active));
  }, true);
  setTab(active);
})();
"#;

const SETTINGS_JS_KEYS: &[&str] = &["settings.search_no_results"];

/// Igual que `render_page` pero con un aviso opcional (exportar/importar ajustes).
pub fn render_page_with_notice(cfg: &Config, brand_tag: &str, notice: Option<&str>) -> String {
    render_page_with_section(cfg, brand_tag, notice, "inicio")
}

/// URI `data:` de la página de ajustes con un aviso y una sección inicial.
pub fn page_url_with_section(
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
    section: &str,
) -> String {
    data_url(&render_page_with_section(cfg, brand_tag, notice, section))
}

/// Genera la página de Ajustes mostrando inicialmente la sección indicada (`inicio`,
/// `apariencia`, `navegacion`, `memoria`, `escudos`, `privacidad` o `idioma`). La barra
/// lateral y el buscador filtran las secciones/filas en el navegador; las acciones de
/// ajustes recuerdan la sección activa con `#view=<sección>`.
pub fn render_page_with_section(
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
    section: &str,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let active = normalize_section(section).unwrap_or("inicio");
    let css = format!("{PAGE_STYLE}{SETTINGS_LAYOUT_CSS}");
    let mut html = String::with_capacity(8192);
    html.push_str(&crate::page_theme::page_start_config(
        tr("settings.title"),
        &css,
        cfg,
    ));
    html.push_str(&format!(
        "<body class=\"settings\" data-section=\"{active}\"><div class=\"set-shell\">"
    ));

    // ---- Barra lateral ----
    html.push_str("<aside class=\"set-side\">");
    html.push_str(&format!(
        "<div class=\"set-brand\"><span class=\"orb\"></span><strong>Jupiter</strong><span class=\"tag\">{}</span></div>",
        escape_html(brand_tag)
    ));
    html.push_str(&format!(
        "<p class=\"eyebrow\">{}</p><h1>{}</h1>",
        escape_html(tr("settings.eyebrow")),
        escape_html(tr("settings.title"))
    ));
    html.push_str(&format!(
        "<nav class=\"set-nav\" aria-label=\"{}\">",
        escape_html(tr("settings.nav_aria"))
    ));
    let nav_items = [
        ("inicio", ICON_HOME, "settings.nav_inicio"),
        ("apariencia", ICON_PALETTE, "settings.nav_apariencia"),
        ("navegacion", ICON_GLOBE, "settings.nav_navegacion"),
        ("memoria", ICON_BOLT, "settings.nav_memoria"),
        ("escudos", ICON_SHIELD, "settings.nav_escudos"),
        ("privacidad", ICON_PRIVACY, "settings.nav_privacidad"),
        ("idioma", ICON_LANGUAGE, "settings.nav_idioma"),
    ];
    for (id, icon, key) in nav_items {
        let cls = if id == active { "set-tab on" } else { "set-tab" };
        html.push_str(&format!(
            "<button type=\"button\" class=\"{cls}\" data-tab=\"{id}\"><span class=\"ico\">{icon}</span><span>{}</span></button>",
            escape_html(tr(key))
        ));
    }
    html.push_str("</nav></aside>");

    // ---- Contenido principal ----
    html.push_str("<div class=\"set-main\">");
    html.push_str(&format!(
        "<header class=\"set-top\"><label class=\"set-search\">{ICON_SEARCH_S}<input id=\"set-search\" type=\"search\" autocomplete=\"off\" spellcheck=\"false\" aria-label=\"{}\" placeholder=\"{}\"></label></header>",
        escape_html(tr("settings.search_aria")),
        escape_html(tr("settings.search_placeholder"))
    ));
    html.push_str("<div class=\"set-content\">");
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }
    let open_section = |id: &str| -> String {
        if id == active {
            format!("<section class=\"set-section\" data-section=\"{id}\">")
        } else {
            format!("<section class=\"set-section\" data-section=\"{id}\" hidden>")
        }
    };

    // ---- Inicio: accesos rápidos + reset + pista de config.txt ----
    let quick_links = [
        (crate::privacy::OPEN_URL, tr("settings.link_privacy")),
        (EXPORT_URL, tr("settings.link_export")),
        (IMPORT_URL, tr("settings.link_import")),
        (crate::passwords::ACTION_BASE, tr("settings.link_passwords")),
        (crate::profiles::ACTION_BASE, tr("settings.link_profiles")),
        (crate::update::OPEN_URL, tr("settings.link_updates")),
    ]
    .iter()
    .map(|(href, label)| {
        format!(
            "<a class=\"upd\" href=\"{href}\">{}</a>",
            escape_html(label)
        )
    })
    .collect::<String>();
    let reset_link = format!(
        "<a class=\"reset\" href=\"{ACTION_PREFIX}reset=1\">{}</a>",
        escape_html(tr("settings.reset"))
    );
    let inicio_body = format!(
        "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"foot-actions\">{quick_links}</span></div><div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"opts\">{reset_link}</span></div><p class=\"hint set-hint\"><kbd>Ctrl</kbd> + <kbd>,</kbd> {} <kbd>config.txt</kbd>.</p>",
        escape_html(tr("settings.quick_access")),
        escape_html(tr("settings.quick_access_desc")),
        escape_html(tr("settings.reset_title")),
        escape_html(tr("settings.reset_desc")),
        escape_html(tr("settings.footer_hint"))
    );
    html.push_str(&open_section("inicio"));
    html.push_str(&card(ICON_HOME, tr("settings.nav_inicio"), &inicio_body));
    html.push_str("</section>");

    // ---- Idioma ----
    let mut language = String::new();
    let auto_lang = crate::i18n::resolve("auto", &crate::i18n::system_locale());
    let auto_label = tf("settings.language_auto_named", &[auto_lang.native_name]);
    let auto_on = cfg.language.eq_ignore_ascii_case("auto");
    let mut language_opts = opt(&auto_label, auto_on, "language=auto");
    for available in crate::i18n::LANGUAGES {
        language_opts.push_str(&opt(
            available.native_name,
            cfg.language.eq_ignore_ascii_case(available.code),
            &format!("language={}", available.code),
        ));
    }
    language.push_str(&row(
        tr("settings.language_title"),
        tr("settings.language_desc"),
        &language_opts,
    ));
    html.push_str(&open_section("idioma"));
    html.push_str(&card(
        ICON_LANGUAGE,
        tr("settings.language_card"),
        &language,
    ));
    html.push_str("</section>");

    // ---- Apariencia ----
    let mut look = String::new();
    let accent_opts: String = crate::page_theme::ACCENTS
        .iter()
        .map(|a| {
            opt(
                &crate::page_theme::accent_label(lang, a.id),
                cfg.accent == a.id,
                &format!("accent={}", a.id),
            )
        })
        .collect();
    look.push_str(&row(
        tr("settings.accent"),
        tr("settings.accent_desc"),
        &accent_opts,
    ));
    let bg_opts: String = crate::page_theme::BACKGROUNDS
        .iter()
        .map(|b| {
            opt(
                &crate::page_theme::background_label(lang, b.id),
                cfg.page_theme == b.id,
                &format!("page_theme={}", b.id),
            )
        })
        .collect();
    look.push_str(&row(
        tr("settings.page_theme"),
        tr("settings.page_theme_desc"),
        &bg_opts,
    ));
    look.push_str(&row(
        tr("settings.mica_title"),
        tr("settings.mica_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.enabled"), cfg.mica, "mica=1"),
            opt(tr("settings.disabled"), !cfg.mica, "mica=0")
        ),
    ));
    if !cfg.theme_override.is_empty() {
        look.push_str(&format!(
            "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"chips\"><span class=\"chip\">theme.conf</span></span></div>",
            escape_html(tr("settings.custom_theme")),
            escape_html(tr("settings.custom_theme_desc"))
        ));
    }
    let mut themes = String::new();
    let override_note = if cfg.theme_override.is_empty() {
        tr("settings.themes_note_none")
    } else {
        tr("settings.themes_note_override")
    };
    themes.push_str(&format!(
        "<p class=\"theme-note\">{}</p><div class=\"theme-grid\">",
        escape_html(override_note)
    ));
    let none_on = cfg.theme_preset.is_empty();
    let none_cls = if none_on { "theme-card on" } else { "theme-card" };
    let none_aria = if none_on { " aria-current=\"true\"" } else { "" };
    themes.push_str(&format!(
        "<a class=\"{none_cls}\" href=\"{ACTION_PREFIX}theme_preset=\"{none_aria} data-preset=\"\" title=\"{}\"><span class=\"theme-swatch none\" aria-hidden=\"true\">{THEME_MINI}</span><span class=\"theme-meta\"><strong>{}</strong><small>{}</small></span></a>",
        escape_html(tr("settings.themes_none_title")),
        escape_html(tr("settings.themes_none")),
        escape_html(tr("settings.themes_none_desc"))
    ));
    for preset in crate::page_theme::presets() {
        let on = cfg.theme_preset == preset.id;
        let cls = if on { "theme-card on" } else { "theme-card" };
        let aria = if on { " aria-current=\"true\"" } else { "" };
        let id = escape_html(&preset.id);
        let name = escape_html(&preset_text(lang, preset, "name"));
        let desc = escape_html(&preset_text(lang, preset, "description"));
        let accent = escape_html(&preset.accent);
        let accent_2 = escape_html(&preset.accent_2);
        let bg = escape_html(&preset.bg);
        let accent_text = escape_html(&preset.accent_text);
        themes.push_str(&format!(
            "<a class=\"{cls}\" href=\"{ACTION_PREFIX}theme_preset={id}\"{aria} data-preset=\"{id}\" title=\"{name}\"><span class=\"theme-swatch\" style=\"--sw-accent:{accent};--sw-accent-2:{accent_2};--sw-bg:{bg};--sw-text:{accent_text}\" aria-hidden=\"true\">{THEME_MINI}</span><span class=\"theme-meta\"><strong>{name}</strong><small>{desc}</small></span></a>"
        ));
    }
    themes.push_str("</div>");
    html.push_str(&open_section("apariencia"));
    html.push_str(&card(ICON_PALETTE, tr("settings.appearance"), &look));
    html.push_str(&card(ICON_THEMES, tr("settings.themes"), &themes));
    html.push_str("</section>");

    // ---- Navegación ----
    let mut nav = String::new();
    let engines = [("google", "Google"), ("duckduckgo", "DuckDuckGo"), ("bing", "Bing")];
    let engine_opts: String = engines
        .iter()
        .map(|(id, label)| opt(label, cfg.search_engine == *id, &format!("search_engine={id}")))
        .collect();
    nav.push_str(&row(
        tr("settings.search_engine"),
        tr("settings.search_engine_desc"),
        &engine_opts,
    ));
    nav.push_str(&row(
        tr("settings.bookmarks_bar"),
        tr("settings.bookmarks_bar_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.show"), cfg.show_bookmarks_bar, "show_bookmarks_bar=1"),
            opt(tr("settings.hide"), !cfg.show_bookmarks_bar, "show_bookmarks_bar=0")
        ),
    ));
    nav.push_str(&row(
        tr("settings.status_buttons"),
        tr("settings.status_buttons_desc"),
        &format!(
            "{}{}{}",
            opt(tr("settings.status_auto"), cfg.status_buttons == "auto", "status_buttons=auto"),
            opt(tr("settings.status_always"), cfg.status_buttons == "always", "status_buttons=always"),
            opt(tr("settings.status_never"), cfg.status_buttons == "never", "status_buttons=never")
        ),
    ));
    let mut weather = String::new();
    weather.push_str(&row(
        tr("settings.weather_optional"),
        tr("settings.weather_optional_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.enabled"), cfg.weather_enabled, "weather_enabled=1"),
            opt(tr("settings.disabled"), !cfg.weather_enabled, "weather_enabled=0")
        ),
    ));
    let place_value = escape_html(&cfg.weather_place);
    let place_status = if cfg.weather_place.is_empty() {
        format!(
            "<span class=\"note\">{}</span>",
            escape_html(tr("settings.weather_no_city"))
        )
    } else {
        format!("<span class=\"chip\">{place_value}</span>")
    };
    weather.push_str(&format!(
        "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"chips\">{place_status}</span></div><form class=\"never-form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"text\" name=\"weather_place\" value=\"{place_value}\" placeholder=\"{}\" autocomplete=\"off\" maxlength=\"64\" aria-label=\"{}\"><button type=\"submit\">{}</button></form>",
        escape_html(tr("settings.weather_city")),
        escape_html(tr("settings.weather_city_desc")),
        escape_html(tr("settings.weather_city_placeholder")),
        escape_html(tr("settings.weather_city_aria")),
        escape_html(tr("settings.save_city"))
    ));
    html.push_str(&open_section("navegacion"));
    html.push_str(&card(ICON_GLOBE, tr("settings.navigation"), &nav));
    html.push_str(&card(ICON_CLOUD, tr("settings.weather"), &weather));
    html.push_str("</section>");

    // ---- Memory Saver ----
    let mut memory = String::new();
    memory.push_str(&row(
        tr("settings.memory_saving"),
        tr("settings.memory_saving_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.enabled"), cfg.memory_saver, "memory_saver=1"),
            opt(tr("settings.disabled"), !cfg.memory_saver, "memory_saver=0")
        ),
    ));
    let secs = [
        (60, "1 min"),
        (300, "5 min"),
        (900, "15 min"),
        (1800, "30 min"),
        (0, tr("settings.never")),
    ];
    let sleep_opts: String = secs
        .iter()
        .map(|(n, label)| opt(label, cfg.sleep_after_secs == *n, &format!("sleep_after_secs={n}")))
        .collect();
    memory.push_str(&row(
        tr("settings.sleep_after"),
        tr("settings.sleep_after_desc"),
        &sleep_opts,
    ));
    let ram = [
        (0, tr("settings.no")),
        (256, "256 MB"),
        (512, "512 MB"),
        (1024, "1 GB"),
        (2048, "2 GB"),
    ];
    let ram_opts: String = ram
        .iter()
        .map(|(n, label)| opt(label, cfg.min_free_mb == *n, &format!("min_free_mb={n}")))
        .collect();
    memory.push_str(&row(
        tr("settings.sleep_ram"),
        tr("settings.sleep_ram_desc"),
        &ram_opts,
    ));
    let never_chips = if cfg.sleep_never.is_empty() {
        format!(
            "<span class=\"note\">{}</span>",
            escape_html(tr("settings.never_sleep_empty"))
        )
    } else {
        cfg.sleep_never
            .iter()
            .map(|domain| {
                let d = escape_html(domain);
                format!(
                    "<a class=\"chip\" href=\"{ACTION_PREFIX}sleep_never_remove={d}\" title=\"{}\">{d} ×</a>",
                    escape_html(tr("settings.never_sleep_remove"))
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    memory.push_str(&format!(
        "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"chips\">{never_chips}</span></div><form class=\"never-form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"text\" name=\"sleep_never_add\" placeholder=\"{}\" autocomplete=\"off\" aria-label=\"{}\"><button type=\"submit\">{}</button></form>",
        escape_html(tr("settings.never_sleep_sites")),
        escape_html(tr("settings.never_sleep_sites_desc")),
        escape_html(tr("settings.never_sleep_placeholder")),
        escape_html(tr("settings.never_sleep_aria")),
        escape_html(tr("settings.add_site"))
    ));
    html.push_str(&open_section("memoria"));
    html.push_str(&card(ICON_BOLT, "Memory Saver", &memory));
    html.push_str("</section>");

    // ---- Escudos ----
    let mut shields = row(
        tr("settings.shields_blocking"),
        tr("settings.shields_blocking_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.shields_on"), cfg.shields_enabled, "shields_enabled=1"),
            opt(tr("settings.shields_off"), !cfg.shields_enabled, "shields_enabled=0")
        ),
    );
    shields.push_str(&row(
        tr("settings.https_only"),
        tr("settings.https_only_desc"),
        &format!(
            "{}{}",
            opt(tr("settings.enabled"), cfg.https_only, "https_only=1"),
            opt(tr("settings.disabled"), !cfg.https_only, "https_only=0")
        ),
    ));
    html.push_str(&open_section("escudos"));
    html.push_str(&card(ICON_SHIELD, tr("settings.shields"), &shields));
    html.push_str("</section>");

    // ---- Privacidad ----
    let privacy = format!(
        "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"chips\"><a class=\"opt\" href=\"{}\">{}</a></span></div>",
        escape_html(tr("settings.clear_data")),
        escape_html(tr("settings.clear_data_desc")),
        crate::privacy::OPEN_URL,
        escape_html(tr("settings.open_privacy"))
    );
    html.push_str(&open_section("privacidad"));
    html.push_str(&card(ICON_PRIVACY, tr("settings.privacy"), &privacy));
    html.push_str("</section>");

    html.push_str(&format!(
        "<div id=\"set-no-results\" class=\"set-no-results\" hidden>{}</div>",
        escape_html(tr("settings.search_no_results"))
    ));
    html.push_str("</div></div></div>");
    html.push_str(&crate::i18n::js_bundle(lang, SETTINGS_JS_KEYS));
    html.push_str("<script>");
    html.push_str(SETTINGS_SCRIPT);
    html.push_str("</script></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_sections_search_and_active_section() {
        let mut cfg = Config::default();
        let html = render_page_with_section(&cfg, "CEF", None, "apariencia");
        assert!(html.contains("<body class=\"settings\" data-section=\"apariencia\">"));
        assert!(html.contains("<section class=\"set-section\" data-section=\"apariencia\">"));
        assert!(html.contains("<section class=\"set-section\" data-section=\"memoria\" hidden>"));
        assert!(html.contains("class=\"set-tab on\" data-tab=\"apariencia\""));
        assert!(html.contains("id=\"set-search\""));
        assert!(html.contains("id=\"set-no-results\""));
        assert!(html.contains("\"settings.search_no_results\""));
        for section in SECTIONS {
            assert!(html.contains(&format!("data-tab=\"{section}\"")));
            assert!(html.contains(&format!("data-section=\"{section}\"")));
        }
        assert_eq!(normalize_section("apariencia"), Some("apariencia"));
        assert_eq!(normalize_section(" navegacion "), Some("navegacion"));
        assert_eq!(normalize_section("otra"), None);
        // El idioma cambia los rótulos del sidebar y de la sección activa.
        cfg.language = "en".to_string();
        let en = render_page_with_section(&cfg, "CEF", None, "idioma");
        assert!(en.contains(">Language</span>"));
        assert!(en.contains("class=\"set-tab on\" data-tab=\"idioma\""));
        assert!(en.contains("Search settings…"));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in SETTINGS_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }

    #[test]
    fn language_query_updates_config_and_renders_in_selected_language() {
        let mut cfg = Config::default();
        assert_eq!(cfg.lang().code, "es");
        assert!(!apply_query_to(&mut cfg, "language=es"));
        assert!(apply_query_to(&mut cfg, "language=en"));
        assert_eq!(cfg.language, "en");
        assert_eq!(cfg.lang().code, "en");
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("<h1>Settings</h1>"));
        assert!(html.contains("Browser language"));
        assert!(html.contains("href=\"https://jupiter.invalid/set?language=en\""));
        assert!(apply_query_to(&mut cfg, "language=ru-RU"));
        assert_eq!(cfg.language, "ru");
        let html_ru = render_page(&cfg, "Rust · CEF");
        assert!(html_ru.contains("<h1>Настройки</h1>"));
        assert!(html_ru.contains("Язык браузера"));
        assert!(apply_query_to(&mut cfg, "language=auto"));
        assert_eq!(cfg.language, "auto");
        assert!(!apply_query_to(&mut cfg, "language=klingon"));
        assert_eq!(cfg.language, "auto");
        let imported = parse_import_text("language=en\nmemory_saver=0").unwrap();
        assert_eq!(imported.language, "en");
        assert!(!imported.memory_saver);
    }

    #[test]
    fn https_only_toggle_updates_query_and_renders() {
        let mut cfg = Config::default();
        assert!(!cfg.https_only);
        assert!(!apply_query_to(&mut cfg, "https_only=0"));
        assert!(apply_query_to(&mut cfg, "https_only=1"));
        assert!(cfg.https_only);
        assert!(!apply_query_to(&mut cfg, "https_only=1"));
        assert!(apply_query_to(&mut cfg, "https_only=0"));
        assert!(!cfg.https_only);
        let html = render_page(&Config::default(), "CEF");
        assert!(html.contains("Solo HTTPS (HTTPS-only)"));
        assert!(html.contains("https://jupiter.invalid/set?https_only=1"));
        assert!(html.contains("https://jupiter.invalid/set?https_only=0"));
        let on = Config {
            https_only: true,
            ..Config::default()
        };
        let html_on = render_page(&on, "CEF");
        assert!(html_on.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?https_only=1\">Activado</a>"));
        let text = config::format_config(&on);
        assert!(parse_import_text(&text).unwrap().https_only);
    }

    #[test]
    fn import_text_roundtrips_format_and_rejects_garbage() {
        let cfg = Config {
            search_engine: "bing".to_string(),
            weather_enabled: true,
            weather_place: "Caracas".to_string(),
            sleep_never: vec!["example.com".to_string(), "otro.test".to_string()],
            accent: "amber".to_string(),
            theme_preset: "obsidiana".to_string(),
            ..Config::default()
        };
        let text = config::format_config(&cfg);
        let parsed = parse_import_text(&text).expect("config propio válido");
        assert_eq!(parsed.search_engine, "bing");
        assert!(parsed.weather_enabled);
        assert_eq!(parsed.weather_place, "Caracas");
        assert_eq!(parsed.sleep_never, vec!["example.com", "otro.test"]);
        assert_eq!(parsed.accent, "amber");
        assert_eq!(parsed.theme_preset, "obsidiana");

        // Un archivo mínimo con una sola clave conocida también vale (resto por defecto).
        let partial = parse_import_text("# comentario\nsearch_engine=duckduckgo\n").unwrap();
        assert_eq!(partial.search_engine, "duckduckgo");
        assert_eq!(partial.accent, Config::default().accent);

        assert!(parse_import_text("").is_err());
        assert!(parse_import_text("hola mundo").is_err());
        assert!(parse_import_text("hola mundo\nfoo=bar").is_err());
        assert!(parse_import_text("clave=valor").is_err());
        assert!(parse_import_text("search_engine=bing\nlinea sin igual").is_err());
        assert!(parse_import_text("search_engine=bing\0").is_err());
        assert!(parse_import_text(&"x".repeat(33 * 1024)).is_err());
    }

    #[test]
    fn export_and_import_files_roundtrip_and_reject_bad_input() {
        let dir = std::env::temp_dir().join(format!("jupiter-settings-io-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("jupiter-config.txt");
        let cfg = Config {
            search_engine: "bing".to_string(),
            accent: "rose".to_string(),
            ..Config::default()
        };
        write_export_file(&path, &cfg).unwrap();
        let loaded = read_import_file(&path).unwrap();
        assert_eq!(loaded.search_engine, "bing");
        assert_eq!(loaded.accent, "rose");

        let bad = dir.join("malo.txt");
        std::fs::write(&bad, "no es config").unwrap();
        assert!(read_import_file(&bad).err().unwrap().contains("no válida"));

        let big = dir.join("grande.txt");
        std::fs::write(&big, "x".repeat(33 * 1024)).unwrap();
        assert!(read_import_file(&big)
            .err()
            .unwrap()
            .contains("demasiado grande"));

        let missing = dir.join("no-existe.txt");
        assert!(read_import_file(&missing)
            .err()
            .unwrap()
            .contains("No se pudo leer"));
        assert!(write_export_file(&dir.join("sub").join("no.txt"), &cfg).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn page_links_export_and_import_and_escapes_notice() {
        let html = render_page_with_notice(
            &Config::default(),
            "CEF",
            Some("Ajustes importados desde <ruta> & 1"),
        );
        assert!(html.contains(EXPORT_URL));
        assert!(html.contains(IMPORT_URL));
        assert!(html.contains("Exportar ajustes"));
        assert!(html.contains("Importar ajustes"));
        assert!(html.contains("Ajustes importados desde &lt;ruta&gt; &amp; 1"));
        assert!(!html.contains("Ajustes importados desde <ruta>"));
        assert!(!render_page(&Config::default(), "CEF").contains("role=\"status\""));
    }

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
        let mut cfg = Config {
            memory_saver: false,
            page_theme: "black".to_string(),
            accent: "rose".to_string(),
            theme_preset: "bosque".to_string(),
            mica: true,
            sleep_never: vec!["example.com".to_string()],
            ..Config::default()
        };
        assert!(apply_query_to(&mut cfg, "reset=1"));
        assert!(cfg.memory_saver);
        assert_eq!(cfg.page_theme, "tierra");
        assert_eq!(cfg.accent, "rust");
        assert_eq!(cfg.theme_preset, "");
        assert!(!cfg.mica);
        assert!(cfg.sleep_never.is_empty());
    }

    #[test]
    fn query_selects_clears_and_rejects_theme_preset() {
        let mut cfg = Config::default();
        assert!(apply_query_to(&mut cfg, "theme_preset=bosque"));
        assert_eq!(cfg.theme_preset, "bosque");
        assert!(!apply_query_to(&mut cfg, "theme_preset=bosque"));
        assert!(apply_query_to(
            &mut cfg,
            "theme_preset=pergamino&accent=amber&page_theme=ocean&mica=1"
        ));
        assert_eq!(cfg.theme_preset, "pergamino");
        assert_eq!(cfg.accent, "amber");
        assert_eq!(cfg.page_theme, "ocean");
        assert!(cfg.mica);
        assert!(!apply_query_to(
            &mut cfg,
            "theme_preset=no-existe&accent=neon&page_theme=neon"
        ));
        assert_eq!(cfg.theme_preset, "pergamino");
        assert_eq!(cfg.accent, "amber");
        assert_eq!(cfg.page_theme, "ocean");
        assert!(cfg.mica);
        assert!(apply_query_to(&mut cfg, "theme_preset="));
        assert_eq!(cfg.theme_preset, "");
        assert!(!apply_query_to(&mut cfg, "theme_preset="));
        assert!(apply_query_to(&mut cfg, "theme_preset=azul-hielo"));
        assert_eq!(cfg.theme_preset, "azul-hielo");
        assert!(apply_query_to(&mut cfg, "theme_preset=none"));
        assert_eq!(cfg.theme_preset, "");
        assert!(apply_query_to(&mut cfg, "theme_preset=bosque"));
        assert!(apply_query_to(&mut cfg, "reset=1"));
        assert_eq!(cfg.theme_preset, "");
        assert_eq!(cfg.accent, "rust");
        assert_eq!(cfg.page_theme, "tierra");
        assert!(!cfg.mica);
    }

    #[test]
    fn page_renders_theme_presets_and_marks_active() {
        let mut cfg = Config::default();
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("Temas predefinidos"));
        assert!(html.contains("href=\"https://jupiter.invalid/set?theme_preset=\""));
        assert!(html.contains(
            "class=\"theme-card on\" href=\"https://jupiter.invalid/set?theme_preset=\" aria-current=\"true\""
        ));
        for preset in crate::page_theme::presets() {
            let href = format!("href=\"{ACTION_PREFIX}theme_preset={}\"", preset.id);
            assert!(html.contains(&href), "falta enlace {}", preset.id);
            let swatch = format!(
                "style=\"--sw-accent:{};--sw-accent-2:{};--sw-bg:{};--sw-text:{}\"",
                preset.accent, preset.accent_2, preset.bg, preset.accent_text
            );
            assert!(html.contains(&swatch), "falta swatch {}", preset.id);
        }
        assert_eq!(html.matches("class=\"theme-mini\"").count(), crate::page_theme::presets().len() + 1);
        assert!(html.contains("class=\"theme-mini-bar\""));
        assert!(html.contains("class=\"theme-mini-pill\""));
        assert!(html.contains("class=\"theme-swatch none\""));
        assert!(!html.contains(
            "class=\"theme-card on\" href=\"https://jupiter.invalid/set?theme_preset=bosque\""
        ));

        cfg.theme_preset = "bosque".to_string();
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains(
            "class=\"theme-card on\" href=\"https://jupiter.invalid/set?theme_preset=bosque\" aria-current=\"true\""
        ));
        assert!(!html.contains(
            "class=\"theme-card on\" href=\"https://jupiter.invalid/set?theme_preset=\""
        ));
        assert!(html.contains("--accent:#4caf7d"));
        assert!(html.contains("--bg:#0c1712"));
        assert!(html.contains("href=\"https://jupiter.invalid/set?theme_preset=\""));
    }

    #[test]
    fn page_marks_active_options_and_escapes_nothing_dynamic() {
        let cfg = Config {
            page_theme: "black".to_string(),
            accent: "rose".to_string(),
            search_engine: "duckduckgo".to_string(),
            ..Config::default()
        };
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
        assert!(!html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?page_theme=tierra\""));
        assert!(!html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?accent=rust\""));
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
    fn query_selects_status_buttons_and_reset_restores_auto() {
        let mut cfg = Config::default();
        assert_eq!(cfg.status_buttons, "auto");
        assert!(apply_query_to(&mut cfg, "status_buttons=always"));
        assert_eq!(cfg.status_buttons, "always");
        assert!(apply_query_to(&mut cfg, "status_buttons=never"));
        assert_eq!(cfg.status_buttons, "never");
        assert!(!apply_query_to(&mut cfg, "status_buttons=basura"));
        assert_eq!(cfg.status_buttons, "never");
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("Botones de Memory Saver y Descargas"));
        assert!(html.contains("href=\"https://jupiter.invalid/set?status_buttons=never\""));
        assert!(html.contains("href=\"https://jupiter.invalid/set?status_buttons=auto\""));
        assert!(apply_query_to(&mut cfg, "reset=1"));
        assert_eq!(cfg.status_buttons, "auto");
    }

    #[test]
    fn page_shows_weather_place_escaped() {
        let cfg = Config {
            weather_enabled: true,
            weather_place: "<x> & \"y\"".to_string(),
            ..Config::default()
        };
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("value=\"&lt;x&gt; &amp; &quot;y&quot;\""));
        assert!(html.contains("class=\"opt on\" href=\"https://jupiter.invalid/set?weather_enabled=1\""));
        assert!(!html.contains("value=\"<x>"));
    }

    #[test]
    fn page_shows_sleep_never_chips_escaped() {
        let cfg = Config {
            sleep_never: vec!["<x>.com".to_string(), "banco.es".to_string()],
            ..Config::default()
        };
        let html = render_page(&cfg, "Rust · CEF");
        assert!(html.contains("sleep_never_remove=&lt;x&gt;.com"));
        assert!(html.contains("sleep_never_remove=banco.es"));
        assert!(!html.contains("<x>.com"));
    }

    #[test]
    fn page_brand_is_parameterizable() {
        let cfg = Config {
            sleep_never: vec!["example.com".to_string()],
            ..Config::default()
        };
        let servo = render_page(&cfg, "Servo");
        assert!(servo.contains("Servo"));
        assert!(!servo.contains("Rust · CEF"));
        assert!(servo.contains("sleep_never_remove=example.com"));
        assert!(servo.contains("Memory Saver"));
        let cef = render_page(&cfg, "Rust · CEF");
        assert!(cef.contains("Rust · CEF"));
    }
    #[test]
    fn theme_presets_render_localized_names_and_descriptions() {
        let en = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let html = render_page(&en, "CEF");
        assert!(html.contains("<html lang=\"en\">"));
        assert!(html.contains("<strong>Obsidian</strong>"));
        assert!(html.contains("Neutral dark with lavender accents"));
        assert!(!html.contains("Oscura neutra con acentos lavanda"));
        let ru = Config {
            language: "ru".to_string(),
            ..Config::default()
        };
        let html = render_page(&ru, "CEF");
        assert!(html.contains("<html lang=\"ru\">"));
        assert!(html.contains("<strong>Обсидиан</strong>"));
        assert!(html.contains("Нейтральная тёмная тема с лавандовыми акцентами"));
    }

}
