//! Página interna de Escudos (`Ctrl+...` no; se abre desde el botón Escudos de la barra).
//!
//! Muestra el estado del sitio actual, el contador global y por sitio desglosado por tipo
//! de recurso, permite activar/desactivar Escudos en el dominio actual y gestionar la
//! allowlist persistente (`shields_allowlist` en `config.txt`). Los enlaces internos
//! `https://jupiter.invalid/shields?...` se interceptan en `RequestHandler::on_before_browse`.
//!
//! Módulo puro compartido: el render, el parseo de acciones y `apply_action_to` viven aquí;
//! la lectura/escritura de `STATE`, `shields`, `config::save` y `native_ui` queda en la
//! fachada CEF `src/shields_page.rs`.

use crate::config::{self, Config};
use crate::html::data_url;
use crate::shields::BlockStats;

/// Prefijo de las acciones de la página de Escudos.
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/shields?";
const ACTION_BASE: &str = "https://jupiter.invalid/shields";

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

fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(k), percent_decode(v))
        })
        .collect()
}

/// Reconoce una URL de acción de Escudos y devuelve `(site, pares)` ya normalizados.
/// Devuelve `None` si la URL no pertenece a esta página.
pub fn parse_action(url: &str) -> Option<(String, Vec<(String, String)>)> {
    let query = url.strip_prefix(ACTION_PREFIX).or_else(|| {
        if url == ACTION_BASE || url.starts_with(&format!("{ACTION_BASE}?")) {
            url.split_once('?').map(|(_, q)| q)
        } else {
            None
        }
    })?;
    let pairs = parse_query(query);
    let site = pairs
        .iter()
        .find(|(k, _)| k == "site")
        .and_then(|(_, v)| config::normalize_domain(v))
        .unwrap_or_default();
    Some((site, pairs))
}

/// URL `data:` de la página de Escudos a partir de un estado ya copiado (función pura).
#[allow(clippy::too_many_arguments)]
pub fn page_url(
    site_norm: &str,
    cfg: &Config,
    total: &BlockStats,
    site_stats: &BlockStats,
    allowlist: &[String],
    engine_kind: &str,
    site_allowed: bool,
    brand_tag: &str,
) -> String {
    data_url(&render_page(
        site_norm,
        cfg,
        total,
        site_stats,
        allowlist,
        engine_kind,
        site_allowed,
        brand_tag,
    ))
}

/// Aplica los parámetros (`clave=valor&...`) a la config. Devuelve `(cambios, reset_stats)`.
pub fn apply_action_to(cfg: &mut Config, site: &str, pairs: &[(String, String)]) -> (bool, bool) {
    let mut changed = false;
    let mut reset_stats = false;
    for (key, value) in pairs {
        match key.as_str() {
            "site_toggle" if !site.is_empty() => {
                if cfg.shields_allowlist.iter().any(|d| d == site) {
                    cfg.shields_allowlist.retain(|d| d != site);
                } else {
                    cfg.shields_allowlist.push(site.to_string());
                    cfg.shields_allowlist.sort();
                    cfg.shields_allowlist.dedup();
                }
                changed = true;
            }
            "allow_add" => {
                if let Some(domain) = config::normalize_domain(value)
                    && !cfg.shields_allowlist.iter().any(|d| d == &domain) {
                        cfg.shields_allowlist.push(domain);
                        cfg.shields_allowlist.sort();
                        cfg.shields_allowlist.dedup();
                        changed = true;
                    }
            }
            "allow_remove" => {
                if let Some(domain) = config::normalize_domain(value) {
                    let before = cfg.shields_allowlist.len();
                    cfg.shields_allowlist.retain(|d| d != &domain);
                    if cfg.shields_allowlist.len() != before {
                        changed = true;
                    }
                }
            }
            "global" => {
                let enabled = matches!(value.as_str(), "1" | "true" | "on" | "si");
                if cfg.shields_enabled != enabled {
                    cfg.shields_enabled = enabled;
                    changed = true;
                }
            }
            "cosmetic_filters" | "scriptlets" | "cookie_notices" => {
                let enabled = matches!(value.as_str(), "1" | "true" | "on" | "si");
                match key.as_str() {
                    "cosmetic_filters" if cfg.cosmetic_filters != enabled => {
                        cfg.cosmetic_filters = enabled;
                        changed = true;
                    }
                    "scriptlets" if cfg.scriptlets != enabled => {
                        cfg.scriptlets = enabled;
                        changed = true;
                    }
                    "cookie_notices" if cfg.cookie_notices != enabled => {
                        cfg.cookie_notices = enabled;
                        changed = true;
                    }
                    _ => {}
                }
            }
            "reset_stats" => reset_stats = true,
            _ => {}
        }
    }
    (changed, reset_stats)
}

fn category_key(label: &str) -> &'static str {
    match label {
        "Scripts" => "shields.cat_scripts",
        "Imágenes" => "shields.cat_images",
        "XHR/fetch" => "shields.cat_xhr",
        "Subframes" => "shields.cat_subframes",
        "Estilos" => "shields.cat_styles",
        "Media" => "shields.cat_media",
        "Fuentes" => "shields.cat_fonts",
        _ => "shields.cat_other",
    }
}

fn bars_html(stats: &BlockStats, empty_message: &str, lang: crate::i18n::Lang) -> String {
    let rows = stats.breakdown();
    if rows.is_empty() {
        return format!("<p class=\"note\">{}</p>", escape_html(empty_message));
    }
    let max = rows.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let mut out = String::from("<div class=\"bars\">");
    for (label, count) in rows {
        let pct = (count as f64 * 100.0 / max as f64).max(3.0);
        let label = crate::i18n::t(lang, category_key(label));
        out.push_str(&format!(
            "<div class=\"bar-row\"><span>{label}</span><span class=\"bar-track\"><span class=\"bar-fill\" style=\"width:{pct:.1}%\"></span></span><span class=\"bar-num\">{count}</span></div>"
        ));
    }
    out.push_str("</div>");
    out
}

const PAGE_CSS: &str = r#"
.shell{max-width:980px}
.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px;margin-bottom:14px}
@media(max-width:780px){.grid{grid-template-columns:1fr}}
.card{padding:20px 22px}
h2{margin:0 0 14px;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#c9cfdd;font-weight:750}
.card-head{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;margin-bottom:8px}
.card-head h2{margin:0}
.site-line{display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:10px}
.site-name{font-size:18px;font-weight:700;color:var(--text-strong);word-break:break-all;line-height:1.25}
.status{display:inline-flex;align-items:center;gap:6px;padding:5px 10px;border-radius:999px;font-size:11px;font-weight:700;white-space:nowrap}
.status.on{color:#9ff0c6;background:rgba(126,226,168,.10);border:1px solid rgba(126,226,168,.28)}
.status.off{color:#ffd8a1;background:rgba(255,210,138,.10);border:1px solid rgba(255,210,138,.28)}
.status.allow{color:var(--accent-text);background:rgba(var(--accent-rgb),.12);border:1px solid rgba(var(--accent-rgb),.30)}
.big{font-size:36px;font-weight:800;letter-spacing:-.03em;line-height:1;color:var(--text-strong);margin:4px 0 14px}
.big small{font-size:12px;font-weight:600;color:var(--muted);letter-spacing:0;margin-left:7px}
.meta{color:var(--muted);font-size:12.5px;margin:0 0 12px}
.actions{display:flex;gap:8px;flex-wrap:wrap;margin-top:14px}
.btn{display:inline-flex;align-items:center;gap:7px;padding:8px 12px;border-radius:11px;font-size:12px;font-weight:650;text-decoration:none;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));border:1px solid transparent;transition:filter .15s,border-color .15s,background .15s}
.btn:hover{filter:brightness(1.07)}
.btn.ghost{color:var(--text);background:rgba(255,255,255,.04);border-color:var(--border)}
.btn.ghost:hover{border-color:rgba(var(--accent-rgb),.55);background:rgba(var(--accent-rgb),.09)}
.btn.warn{color:#ffd8a1;background:rgba(255,210,138,.08);border-color:rgba(255,210,138,.24)}
.bars{display:flex;flex-direction:column;gap:9px;margin-top:4px}
.bar-row{display:grid;grid-template-columns:88px minmax(0,1fr) 42px;align-items:center;gap:10px;font-size:12px;color:var(--muted)}
.bar-track{height:8px;border-radius:999px;background:rgba(255,255,255,.05);overflow:hidden;display:block}
.bar-fill{display:block;height:100%;border-radius:999px;background:linear-gradient(90deg,var(--accent),var(--accent-2));min-width:4px}
.bar-num{text-align:right;font-variant-numeric:tabular-nums;color:#cfd5e2;font-weight:650}
.allow-list{display:flex;gap:8px;flex-wrap:wrap;margin:0 0 14px;padding:0;list-style:none}
.allow-item{display:inline-flex;align-items:center;gap:8px;padding:7px 10px;border-radius:10px;background:rgba(255,255,255,.04);border:1px solid var(--border);font-size:12.5px;color:#dfe4ef}
.allow-item a{display:inline-grid;place-items:center;width:18px;height:18px;border-radius:6px;color:var(--faint);text-decoration:none;background:rgba(255,255,255,.05);font-weight:700}
.allow-item a:hover{color:#fff;background:rgba(255,107,107,.28)}
.allow-form{display:flex;gap:8px;flex-wrap:wrap}
.allow-form input[type=text]{flex:1;min-width:220px;height:40px;border-radius:11px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:13px;padding:0 12px;outline:none}
.allow-form input[type=text]:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16)}
.allow-form button{height:40px;padding:0 16px;border-radius:11px;border:none;font-size:12.5px;font-weight:700;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));cursor:pointer}
.note{margin:10px 0 0;color:var(--faint);font-size:12px;line-height:1.45}
.row{display:flex;align-items:center;justify-content:space-between;gap:18px;padding:14px 0;border-top:1px solid rgba(255,255,255,.06);flex-wrap:wrap}
.row:first-of-type{border-top:none}
.label{display:flex;flex-direction:column;gap:2px;min-width:210px;flex:1}
.label strong{font-size:14px;font-weight:650;color:var(--text-strong)}
.label small{font-size:12px;color:var(--muted)}
.opts{display:flex;gap:6px;flex-wrap:wrap}
.opt{display:inline-block;padding:7px 12px;border-radius:10px;font-size:12px;font-weight:650;text-decoration:none;color:var(--muted);background:rgba(255,255,255,.04);border:1px solid var(--border);transition:color .15s,border-color .15s,background .15s}
.opt:hover{color:#fff;border-color:rgba(var(--accent-rgb),.55);background:rgba(var(--accent-rgb),.09)}
.opt.on{color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));border-color:transparent;box-shadow:0 5px 16px rgba(var(--accent-rgb),.24)}
"#;

fn opt_link(label: &str, active: bool, key: &str, value: &str, site: &str) -> String {
    let cls = if active { "opt on" } else { "opt" };
    format!(
        "<a class=\"{cls}\" href=\"{ACTION_PREFIX}{key}={value}&site={site}\">{label}</a>"
    )
}

/// Genera el HTML de la página de Escudos (función pura a partir del estado indicado).
#[allow(clippy::too_many_arguments)]
pub fn render_page(
    site_norm: &str,
    cfg: &Config,
    total: &BlockStats,
    site_stats: &BlockStats,
    allowlist: &[String],
    engine_kind: &str,
    site_allowed: bool,
    brand_tag: &str,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let site_escaped = escape_html(site_norm);
    let global_on = cfg.shields_enabled;

    let mut html = String::with_capacity(8192);
    html.push_str(&crate::page_theme::page_start_config(
        tr("shields.title"),
        PAGE_CSS,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{} ",
        escape_html(tr("shields.eyebrow")),
        escape_html(tr("shields.title")),
        escape_html(tr("shields.subtitle"))
    ));
    html.push_str(&escape_html(if engine_kind == "lists" {
        tr("shields.engine_lists")
    } else {
        tr("shields.engine_basic")
    }));
    html.push_str("</p></div><div class=\"actions\"><a class=\"btn ghost\" href=\"");
    html.push_str(ACTION_PREFIX);
    html.push_str("reset_stats=1");
    if !site_norm.is_empty() {
        html.push_str("&site=");
        html.push_str(&site_escaped);
    }
    html.push_str(&format!("\">{}</a></div></header>", escape_html(tr("shields.reset_stats"))));

    // Tarjeta del sitio actual.
    html.push_str(&format!(
        "<div class=\"grid\"><section class=\"card\"><div class=\"card-head\"><h2>{}</h2>",
        escape_html(tr("shields.current_site"))
    ));
    if site_norm.is_empty() {
        html.push_str(&format!(
            "<span class=\"status off\">{}</span>",
            escape_html(tr("shields.no_site"))
        ));
    } else if !global_on {
        html.push_str(&format!(
            "<span class=\"status off\">{}</span>",
            escape_html(tr("shields.disabled"))
        ));
    } else if site_allowed {
        html.push_str(&format!(
            "<span class=\"status allow\">{}</span>",
            escape_html(tr("shields.allowlisted"))
        ));
    } else {
        html.push_str(&format!(
            "<span class=\"status on\">{}</span>",
            escape_html(tr("shields.protected"))
        ));
    }
    html.push_str("</div>");
    if site_norm.is_empty() {
        html.push_str(&format!(
            "<p class=\"site-name\">{}</p><p class=\"meta\">{}</p>",
            escape_html(tr("shields.no_site_active")),
            escape_html(tr("shields.no_site_hint"))
        ));
    } else {
        html.push_str(&format!(
            "<p class=\"site-name\">{site_escaped}</p><div class=\"big\">{}<small>{}</small></div>",
            site_stats.total(),
            escape_html(tr("shields.blocked_on_site"))
        ));
        html.push_str(&bars_html(
            site_stats,
            tr("shields.site_empty"),
            lang,
        ));
        html.push_str(&format!(
            "<p class=\"meta\" style=\"margin-top:12px\">{}</p>",
            escape_html(tr("shields.changes_reload"))
        ));
    }
    html.push_str("</section>");

    // Tarjeta global.
    html.push_str(&format!(
        "<section class=\"card\"><div class=\"card-head\"><h2>{}</h2>",
        escape_html(tr("shields.global_summary"))
    ));
    let global_status = if global_on {
        format!(
            "<span class=\"status on\">{}</span>",
            escape_html(tr("shields.enabled"))
        )
    } else {
        format!(
            "<span class=\"status off\">{}</span>",
            escape_html(tr("shields.disabled_plural"))
        )
    };
    html.push_str(&global_status);
    html.push_str("</div>");
    html.push_str(&format!(
        "<div class=\"big\">{}<small>{}</small></div>",
        total.total(),
        escape_html(tr("shields.blocked_total"))
    ));
    html.push_str(&bars_html(
        total,
        tr("shields.global_empty"),
        lang,
    ));
    html.push_str("<div class=\"actions\">");
    if !site_norm.is_empty() && global_on {
        if site_allowed {
            html.push_str(&format!(
                "<a class=\"btn\" href=\"{ACTION_PREFIX}site_toggle=1&site={site_escaped}\">{}</a>",
                escape_html(tr("shields.activate_site"))
            ));
        } else {
            html.push_str(&format!(
                "<a class=\"btn warn\" href=\"{ACTION_PREFIX}site_toggle=1&site={site_escaped}\">{}</a>",
                escape_html(tr("shields.deactivate_site"))
            ));
        }
    }
    html.push_str(&format!(
        "<a class=\"btn ghost\" href=\"{ACTION_PREFIX}global={}&site={site_escaped}\">{}</a>",
        if global_on { 0 } else { 1 },
        escape_html(if global_on {
            tr("shields.disable_global")
        } else {
            tr("shields.enable_global")
        })
    ));
    html.push_str("</div><p class=\"note\">");
    if !site_norm.is_empty() && global_on && site_allowed {
        html.push_str(&escape_html(tr("shields.note_allowlisted")));
    } else if !site_norm.is_empty() && global_on {
        html.push_str(&escape_html(tr("shields.note_protecting")));
    } else {
        html.push_str(&escape_html(tr("shields.note_global")));
    }
    html.push_str("</p></section></div>");

    // Filtros de página: cosméticos, scriptlets y avisos de cookies.
    html.push_str(&format!(
        "<section class=\"card\" style=\"margin-bottom:14px\"><h2>{}</h2>",
        escape_html(tr("shields.page_filters"))
    ));
    for (title, desc, key, active) in [
        (
            tr("shields.cosmetic_title"),
            tr("shields.cosmetic_desc"),
            "cosmetic_filters",
            cfg.cosmetic_filters,
        ),
        (
            tr("shields.scriptlets_title"),
            tr("shields.scriptlets_desc"),
            "scriptlets",
            cfg.scriptlets,
        ),
        (
            tr("shields.cookies_title"),
            tr("shields.cookies_desc"),
            "cookie_notices",
            cfg.cookie_notices,
        ),
    ] {
        html.push_str(&format!(
            "<div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"opts\">{}{}</span></div>",
            escape_html(title),
            escape_html(desc),
            opt_link(tr("shields.on"), active, key, "1", &site_escaped),
            opt_link(tr("shields.off"), !active, key, "0", &site_escaped)
        ));
    }
    html.push_str(&format!(
        "<p class=\"note\">{}</p></section>",
        escape_html(tr("shields.scriptlets_note"))
    ));

    // Allowlist.
    html.push_str(&format!(
        "<section class=\"card\"><h2>{}</h2><p class=\"meta\">{}</p>",
        escape_html(tr("shields.allowlist_title")),
        escape_html(tr("shields.allowlist_desc"))
    ));
    if allowlist.is_empty() {
        html.push_str(&format!(
            "<p class=\"note\" style=\"margin:0 0 14px\">{}</p>",
            escape_html(tr("shields.allowlist_empty"))
        ));
    } else {
        html.push_str("<ul class=\"allow-list\">");
        for domain in allowlist {
            let d = escape_html(domain);
            html.push_str(&format!(
                "<li class=\"allow-item\"><span>{d}</span><a href=\"{ACTION_PREFIX}allow_remove={d}&site={site_escaped}\" title=\"{}\">×</a></li>",
                escape_html(tr("shields.allow_remove_title"))
            ));
        }
        html.push_str("</ul>");
    }
    html.push_str("<form class=\"allow-form\" action=\"");
    html.push_str(ACTION_BASE);
    html.push_str(&format!(
        "\" method=\"GET\"><input type=\"text\" name=\"allow_add\" aria-label=\"{}\" placeholder=\"{}\" autocomplete=\"off\"><input type=\"hidden\" name=\"site\" value=\"",
        escape_html(tr("shields.allow_add_aria")),
        escape_html(tr("shields.allow_add_placeholder"))
    ));
    html.push_str(&site_escaped);
    html.push_str(&format!(
        "\"><button type=\"submit\">{}</button></form>",
        escape_html(tr("shields.allow_add_btn"))
    ));
    html.push_str(&format!(
        "<p class=\"note\">{}</p></section>",
        tr("shields.allow_note")
    ));
    html.push_str("</main></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shields::BlockStats;

    fn pair(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    #[test]
    fn page_shows_site_status_allowlist_and_stats() {
        let cfg = Config::default();
        let mut total = BlockStats::default();
        total.record("script");
        let mut site_stats = BlockStats::default();
        site_stats.record("script");
        site_stats.record("image");
        let allowlist = vec!["banco.es".to_string()];
        let html = render_page(
            "example.com",
            &cfg,
            &total,
            &site_stats,
            &allowlist,
            "lists",
            false,
            "Rust · CEF",
        );
        assert!(html.contains("example.com"));
        assert!(html.contains("Protegido"));
        assert!(html.contains("Activados"));
        assert!(html.contains("banco.es"));
        assert!(html.contains("allow_remove=banco.es"));
        assert!(html.contains("Desactivar en este sitio"));
        assert!(html.contains("2<small>bloqueados en este sitio"));
        assert!(html.contains("Scripts"));
        assert!(html.contains("Imágenes"));
        assert!(html.contains("listas completas"));
    }

    #[test]
    fn page_marks_allowlisted_site_and_disabled_global() {
        let mut cfg = Config {
            shields_allowlist: vec!["example.com".to_string()],
            ..Config::default()
        };
        let empty = BlockStats::default();
        let html = render_page(
            "example.com",
            &cfg,
            &empty,
            &empty,
            &cfg.shields_allowlist,
            "basic",
            true,
            "Rust · CEF",
        );
        assert!(html.contains("En allowlist"));
        assert!(html.contains("Activar en este sitio"));
        assert!(html.contains("allow_remove=example.com"));
        assert!(html.contains("Aún no hay bloqueos"));

        cfg.shields_enabled = false;
        let html = render_page(
            "example.com",
            &cfg,
            &empty,
            &empty,
            &[],
            "basic",
            false,
            "Rust · CEF",
        );
        assert!(html.contains("Escudos desactivados"));
        assert!(html.contains("Activar Escudos globalmente"));
        let html = render_page(
            "",
            &cfg,
            &empty,
            &empty,
            &[],
            "basic",
            false,
            "Rust · CEF",
        );
        assert!(html.contains("Sin sitio web activo"));
    }

    #[test]
    fn actions_toggle_site_allowlist_global_and_reset() {
        let mut cfg = Config::default();
        assert_eq!(cfg.shields_allowlist, Vec::<String>::new());
        let (changed, reset) = apply_action_to(
            &mut cfg,
            "example.com",
            &[pair("site_toggle", "1"), pair("site", "example.com")],
        );
        assert!(changed && !reset);
        assert_eq!(cfg.shields_allowlist, vec!["example.com"]);
        let (changed, _) = apply_action_to(
            &mut cfg,
            "example.com",
            &[pair("site_toggle", "1")],
        );
        assert!(changed);
        assert!(cfg.shields_allowlist.is_empty());

        let (changed, _) = apply_action_to(
            &mut cfg,
            "",
            &[pair("allow_add", "https://www.Otro.com/x")],
        );
        assert!(changed);
        assert_eq!(cfg.shields_allowlist, vec!["otro.com"]);
        let (changed, _) =
            apply_action_to(&mut cfg, "", &[pair("allow_remove", "otro.com")]);
        assert!(changed);
        assert!(cfg.shields_allowlist.is_empty());

        let (changed, _) = apply_action_to(&mut cfg, "example.com", &[pair("global", "0")]);
        assert!(changed);
        assert!(!cfg.shields_enabled);
        let (changed, _) = apply_action_to(&mut cfg, "example.com", &[pair("global", "1")]);
        assert!(changed);
        assert!(cfg.shields_enabled);
        let (changed, reset) =
            apply_action_to(&mut cfg, "example.com", &[pair("reset_stats", "1")]);
        assert!(!changed && reset);

        let (changed, _) = apply_action_to(
            &mut cfg,
            "example.com",
            &[
                pair("cosmetic_filters", "0"),
                pair("scriptlets", "0"),
                pair("cookie_notices", "0"),
            ],
        );
        assert!(changed);
        assert!(!cfg.cosmetic_filters);
        assert!(!cfg.scriptlets);
        assert!(!cfg.cookie_notices);
    }

    #[test]
    fn brand_tag_and_parse_action_are_pure() {
        let cfg = Config::default();
        let empty = BlockStats::default();
        let html = render_page(
            "<example>",
            &cfg,
            &empty,
            &empty,
            &[],
            "basic",
            false,
            "Motor & <Prueba>",
        );
        assert!(html.contains("Motor &amp; &lt;Prueba&gt;"));
        assert!(html.contains("&lt;example&gt;"));

        assert_eq!(
            parse_action("https://jupiter.invalid/shields?site=Example.COM&site_toggle=1"),
            Some((
                "example.com".to_string(),
                vec![
                    pair("site", "Example.COM"),
                    pair("site_toggle", "1")
                ]
            ))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/shields?"),
            Some((String::new(), Vec::new()))
        );
        assert_eq!(parse_action("https://jupiter.invalid/shields"), None);
        assert_eq!(parse_action("https://example.com/shields?site=a.com"), None);
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let mut total = BlockStats::default();
        total.record("script");
        total.record("image");
        let html = render_page(
            "example.com",
            &cfg,
            &total,
            &total,
            &[],
            "lists",
            false,
            "CEF",
        );
        assert!(html.contains("<title>Shields</title>"));
        assert!(html.contains("Protected"));
        assert!(html.contains("Scripts"));
        assert!(html.contains("Images"));
        assert!(html.contains("full lists"));
        assert!(html.contains("Disable on this site"));
        cfg.language = "ru".to_string();
        let ru = render_page(
            "example.com",
            &cfg,
            &total,
            &total,
            &[],
            "basic",
            false,
            "CEF",
        );
        assert!(ru.contains("<title>Щит</title>"));
        assert!(ru.contains("Защищено"));
        assert!(ru.contains("Скрипты"));
        assert!(ru.contains("встроенный базовый список"));
        assert!(ru.contains("Отключить на этом сайте"));
    }
}
