//! Página interna de Actualizaciones: comprueba GitHub Releases de Jupiter Rust.
//!
//! La página es HTML/JS autocontenido (`data:`) como el resto de páginas internas. Al abrirse
//! (o al pulsar «Volver a comprobar») consulta la API pública de GitHub Releases del repo,
//! compara la etiqueta con la versión instalada y, si hay una nueva, enlaza el instalador o
//! el portable publicados para que los descargue el gestor nativo de descargas. No envía
//! datos del usuario ni consulta nada hasta que se abre la página.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::config::Config;

/// Título de la página interna.
pub const TITLE: &str = "Actualizaciones";
/// URL interna (`jupiter.invalid` no sale a la red) que abre esta página desde Ajustes.
pub const OPEN_URL: &str = "https://jupiter.invalid/update";
/// API pública del último release publicado del repositorio.
pub const RELEASES_API: &str =
    "https://api.github.com/repos/gabrielmolletones19-star/jupiter-rs/releases/latest";
/// Página web de releases (enlace alternativo si no hay API o falla la red).
pub const RELEASES_PAGE: &str = "https://github.com/gabrielmolletones19-star/jupiter-rs/releases";
/// URL interna que inicia la descarga nativa + verificación SHA-256 + aplicación.
pub const INSTALL_URL: &str = "https://jupiter.invalid/update/install";
/// Prefijo de los assets de GitHub que se aceptan para la actualización nativa.
const ASSET_PREFIX: &str =
    "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/";
/// Tamaño máximo del paquete descargado (400 MB).
const MAX_ASSET_BYTES: u64 = 400 * 1024 * 1024;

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

const ICON_UPDATE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.4-5.7"/><path d="M20 4.5v4.2h-4.2"/></svg>"#;

const PAGE_STYLE: &str = r#"
.shell{max-width:860px}
.card{padding:20px 22px;margin-bottom:14px}
.card-head{display:flex;align-items:center;gap:12px;margin-bottom:4px}
.card-icon{width:36px;height:36px;border-radius:12px;display:grid;place-items:center;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);flex:0 0 auto}
.card-icon svg{width:18px;height:18px}
h2{margin:0;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#c9cfdd;font-weight:750}
.row{display:flex;align-items:center;justify-content:space-between;gap:18px;padding:14px 0;border-top:1px solid rgba(255,255,255,.06);flex-wrap:wrap}
.card-head + .row{border-top:none;margin-top:8px}
.label{display:flex;flex-direction:column;gap:2px;min-width:220px;flex:1}
.label strong{font-size:14px;font-weight:650;color:var(--text-strong)}
.label small{font-size:12px;color:var(--muted);line-height:1.5}
.opts{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.version{display:inline-flex;align-items:center;padding:7px 12px;border-radius:10px;font-size:12.5px;font-weight:700;font-variant-numeric:tabular-nums;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.30)}
.btn{display:inline-flex;align-items:center;gap:8px;height:36px;padding:0 14px;border-radius:10px;border:1px solid transparent;font-size:12.5px;font-weight:700;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));cursor:pointer;font-family:inherit}
.btn:disabled{opacity:.65;cursor:default}
.btn.ghost{color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border-color:rgba(var(--accent-rgb),.32)}
.btn.ghost:hover{background:rgba(var(--accent-rgb),.16)}
.btn.ghost:disabled{opacity:.55}
.status{margin:6px 0 0;min-height:17px;color:var(--muted);font-size:12px}
.result{display:flex;flex-direction:column;gap:10px}
.result:not(:empty){margin-top:8px;padding-top:14px;border-top:1px solid rgba(255,255,255,.06)}
.result-title{margin:0;font-size:15px;font-weight:700;color:var(--text-strong)}
.result-title.new{color:var(--success)}
.result-title.err{color:var(--warning)}
.result-text{margin:0;font-size:12.5px;color:var(--muted);line-height:1.55}
.result-actions{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.notes{margin:0;padding:12px 14px;border-radius:12px;border:1px solid var(--border);background:rgba(255,255,255,.03);color:#c9cfdd;font-size:12.5px;line-height:1.55;white-space:pre-wrap;overflow-wrap:anywhere;max-height:260px;overflow-y:auto}
.digest{margin:0;font-size:11.5px;color:var(--muted);word-break:break-all}
.digest code{font-size:11px;color:#c9cfdd;background:rgba(255,255,255,.05);padding:2px 6px;border-radius:6px}
.link{color:var(--accent-text);font-size:12.5px;font-weight:650;text-decoration:none;border-bottom:1px solid rgba(var(--accent-rgb),.35)}
.link:hover{color:#fff;border-bottom-color:#fff}
.footer{margin-top:18px}
kbd{font:inherit;font-size:11px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid var(--border)}
code{font-family:ui-monospace,Consolas,monospace}
"#;

const SCRIPT: &str = r#"
(function () {
  var T = window.__JUPITER_I18N || {};
  function tx(k, fb) { return T[k] || fb; }
  function tf(k, fb, args) {
    var s = tx(k, fb);
    for (var i = 0; i < args.length; i++) s = s.split('{' + i + '}').join(String(args[i]));
    return s;
  }
  var API = __API__;
  var REL = __REL__;
  var INSTALL = __INSTALL__;
  var btn = document.getElementById('check');
  var status = document.getElementById('status');
  var result = document.getElementById('result');
  var currentEl = document.getElementById('current-version');
  var current = currentEl ? currentEl.textContent.trim() : '';

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined && text !== null) e.textContent = text;
    return e;
  }
  function clear(node) {
    while (node.firstChild) node.removeChild(node.firstChild);
  }
  function parseVer(v) {
    v = String(v || '').trim().replace(/^v/i, '');
    var plus = v.indexOf('+');
    if (plus >= 0) v = v.slice(0, plus);
    var dash = v.indexOf('-');
    var pre = dash >= 0 ? v.slice(dash + 1) : '';
    var core = (dash >= 0 ? v.slice(0, dash) : v).split('.');
    if (core.length < 2 || core.length > 3) return null;
    var nums = [];
    for (var i = 0; i < core.length; i++) {
      if (!/^\d+$/.test(core[i])) return null;
      nums.push(parseInt(core[i], 10));
    }
    while (nums.length < 3) nums.push(0);
    return { nums: nums, pre: pre };
  }
  function cmpPre(a, b) {
    if (!a && !b) return 0;
    if (!a) return 1;
    if (!b) return -1;
    var as = a.split('.');
    var bs = b.split('.');
    for (var i = 0; i < Math.max(as.length, bs.length); i++) {
      if (i >= as.length) return -1;
      if (i >= bs.length) return 1;
      var x = as[i], y = bs[i];
      var xn = /^\d+$/.test(x), yn = /^\d+$/.test(y);
      if (xn && yn) {
        var d = parseInt(x, 10) - parseInt(y, 10);
        if (d !== 0) return d < 0 ? -1 : 1;
      } else if (xn !== yn) {
        return xn ? -1 : 1;
      } else if (x !== y) {
        return x < y ? -1 : 1;
      }
    }
    return 0;
  }
  function isNewer(latest, installed) {
    var a = parseVer(latest), b = parseVer(installed);
    if (!a || !b) return false;
    for (var i = 0; i < 3; i++) {
      if (a.nums[i] !== b.nums[i]) return a.nums[i] > b.nums[i];
    }
    return cmpPre(a.pre, b.pre) > 0;
  }
  function trusted(u) {
    return typeof u === 'string' &&
      (u.indexOf('https://github.com/') === 0 || u.indexOf('https://api.github.com/') === 0);
  }
  function pickAsset(assets) {
    var list = (assets || []).filter(function (a) {
      return a && trusted(a.browser_download_url) && typeof a.name === 'string';
    });
    function find(re) {
      for (var i = 0; i < list.length; i++) if (re.test(list[i].name)) return list[i];
      return null;
    }
    return find(/^JupiterRust-setup-.*\.exe$/i) || find(/-portable\.zip$/i) ||
      find(/\.exe$/i) || find(/\.zip$/i) || list[0] || null;
  }
  function sizeText(n) {
    n = Number(n) || 0;
    if (n >= 1048576) return (n / 1048576).toFixed(1).replace('.', ',') + ' MB';
    if (n >= 1024) return Math.round(n / 1024) + ' KB';
    return n + ' B';
  }
  function addLink(parent, href, cls, text) {
    var a = el('a', cls, text);
    a.href = href;
    a.rel = 'noopener';
    parent.appendChild(a);
    return a;
  }
  function show(kind, title, detail) {
    clear(result);
    var t = el('p', 'result-title' + (kind ? ' ' + kind : ''), title);
    result.appendChild(t);
    if (detail) result.appendChild(el('p', 'result-text', detail));
    return result;
  }
  function check() {
    btn.disabled = true;
    btn.textContent = tx('update.js.searching', 'Buscando…');
    status.textContent = tx('update.js.checking', 'Consultando GitHub Releases…');
    clear(result);
    fetch(API, { headers: { Accept: 'application/vnd.github+json' }, cache: 'no-store' })
      .then(function (r) {
        if (r.status === 404) return { missing: true };
        if (!r.ok) throw new Error('HTTP ' + r.status);
        return r.json();
      })
      .then(function (rel) {
        status.textContent = '';
        if (rel.missing || (rel.message && /Not Found/i.test(rel.message))) {
          var box = show('', tx('update.js.no_releases_title', 'Todavía no hay releases publicadas'), tx('update.js.no_releases_text', 'Cuando se publique la primera versión aparecerá aquí. Mientras tanto puedes ver el repositorio en GitHub.'));
          var actions = el('div', 'result-actions');
          addLink(actions, REL, 'link', tx('update.js.view_releases', 'Ver releases en GitHub'));
          box.appendChild(actions);
          return;
        }
        var tag = String(rel.tag_name || '').trim();
        var name = String(rel.name || tag || '').trim();
        if (!tag) {
          var bad = show('err', tx('update.js.bad_release', 'El release no trae una etiqueta de versión válida'));
          var a1 = el('div', 'result-actions');
          addLink(a1, REL, 'link', tx('update.js.view_releases', 'Ver releases en GitHub'));
          bad.appendChild(a1);
          return;
        }
        if (!isNewer(tag, current)) {
          var up = show('', tx('update.js.up_to_date', 'Estás al día'), tf('update.js.up_to_date_detail', 'Tienes la versión {0} y la última publicada es {1}.', [current, tag]));
          if (rel.html_url && trusted(rel.html_url)) {
            var a2 = el('div', 'result-actions');
            addLink(a2, rel.html_url, 'link', tx('update.js.view_notes', 'Ver notas en GitHub'));
            up.appendChild(a2);
          }
          return;
        }
        var newBox = show('new', tf('update.js.new_version', 'Nueva versión disponible: {0}', [name || tag]), tf('update.js.new_version_detail', 'Instalada: {0} · Última publicada: {1}', [current, tag]));
        var asset = pickAsset(rel.assets);
        var actions2 = el('div', 'result-actions');
        if (asset) {
          var dl = addLink(actions2, asset.browser_download_url, 'btn', tf('update.js.download_btn', 'Descargar {0} ({1})', [asset.name, sizeText(asset.size)]));
          dl.setAttribute('download', '');
          addLink(actions2, INSTALL, 'btn ghost', tx('update.js.install_btn', 'Instalar automáticamente'));
        } else {
          actions2.appendChild(el('span', 'result-text', tx('update.js.no_asset', 'El release no trae instalador ni portable publicados.')));
        }
        if (rel.html_url && trusted(rel.html_url)) {
          addLink(actions2, rel.html_url, 'link', tx('update.js.view_github', 'Ver en GitHub'));
        }
        newBox.appendChild(actions2);
        if (asset && typeof asset.digest === 'string' && asset.digest.indexOf('sha256:') === 0) {
          var dg = el('p', 'digest', 'SHA-256: ');
          dg.appendChild(el('code', '', asset.digest.slice(7)));
          dg.appendChild(document.createTextNode(tx('update.js.verify_hint', ' · verifica con certutil -hashfile archivo SHA256')));
          newBox.appendChild(dg);
        }
        if (rel.body && String(rel.body).trim()) {
          newBox.appendChild(el('pre', 'notes', String(rel.body).trim()));
        }
      })
      .catch(function () {
        status.textContent = '';
        var err = show('err', tx('update.js.fetch_error_title', 'No se pudo consultar GitHub'), tx('update.js.fetch_error_text', 'Revisa la conexión (o si un firewall bloquea api.github.com) y vuelve a intentarlo. La página solo consulta la API pública al abrirse o al pulsar el botón.'));
        var a3 = el('div', 'result-actions');
        addLink(a3, REL, 'link', tx('update.js.open_releases', 'Abrir releases en GitHub'));
        err.appendChild(a3);
      })
      .then(function () {
        btn.disabled = false;
        btn.textContent = tx('update.js.check_again', 'Volver a comprobar');
      });
  }
  btn.addEventListener('click', check);
  check();
})();
"#;

const UPDATE_JS_KEYS: &[&str] = &[
    "update.js.searching",
    "update.js.checking",
    "update.js.no_releases_title",
    "update.js.no_releases_text",
    "update.js.view_releases",
    "update.js.bad_release",
    "update.js.up_to_date",
    "update.js.up_to_date_detail",
    "update.js.view_notes",
    "update.js.new_version",
    "update.js.new_version_detail",
    "update.js.download_btn",
    "update.js.install_btn",
    "update.js.no_asset",
    "update.js.view_github",
    "update.js.verify_hint",
    "update.js.fetch_error_title",
    "update.js.fetch_error_text",
    "update.js.open_releases",
    "update.js.check_again",
];

/// Genera el HTML de la página de actualizaciones (función pura para pruebas).
pub fn render_page(current_version: &str, cfg: &Config, brand_tag: &str) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let mut html = String::with_capacity(8192);
    html.push_str(&crate::page_theme::page_start_config(
        tr("update.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        escape_html(tr("update.eyebrow")),
        escape_html(tr("update.title")),
        escape_html(tr("update.subtitle"))
    ));

    html.push_str("<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">");
    html.push_str(ICON_UPDATE);
    html.push_str(&format!(
        "</span><h2>{}</h2></div><div class=\"row\"><span class=\"label\"><strong>Jupiter Rust</strong><small>{}</small></span><span class=\"opts\"><span class=\"version\" id=\"current-version\">",
        escape_html(tr("update.installed_card")),
        escape_html(tr("update.installed_hint"))
    ));
    html.push_str(&escape_html(current_version.trim()));
    html.push_str(&format!(
        "</span><button id=\"check\" class=\"btn\" type=\"button\">{}</button></span></div><p class=\"status\" id=\"status\" role=\"status\" aria-live=\"polite\"></p><div class=\"result\" id=\"result\" aria-live=\"polite\"></div></section>",
        escape_html(tr("update.check_btn"))
    ));

    html.push_str("<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">");
    html.push_str(ICON_UPDATE);
    html.push_str(&format!(
        "</span><h2>{}</h2></div><div class=\"row\"><span class=\"label\"><strong>{}</strong><small>{}</small></span><span class=\"opts\"><a class=\"link\" href=\"",
        escape_html(tr("update.download_card")),
        escape_html(tr("update.download_title")),
        tr("update.download_hint")
    ));
    html.push_str(RELEASES_PAGE);
    html.push_str(&format!(
        "\">{}</a></span></div></section>",
        escape_html(tr("update.all_releases"))
    ));

    html.push_str(&format!(
        "<footer class=\"footer\"><p class=\"hint\">{}</p></footer>",
        tr("update.footer_hint")
    ));
    html.push_str("</main>");
    html.push_str(&crate::i18n::js_bundle(lang, UPDATE_JS_KEYS));
    html.push_str("<script>");
    let script = SCRIPT
        .replace("__API__", &format!("\"{RELEASES_API}\""))
        .replace("__REL__", &format!("\"{RELEASES_PAGE}\""))
        .replace("__INSTALL__", &format!("\"{INSTALL_URL}\""));
    html.push_str(&script);
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página de actualizaciones.
pub fn page_url(current_version: &str, cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(current_version, cfg, brand_tag))
}

// ---------------------------------------------------------------------------
// Aplicador nativo: consulta, descarga con SHA-256 y helper --apply-update
// ---------------------------------------------------------------------------

/// Un asset publicado en el release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Digest que expone GitHub (`sha256:<64 hex>`), si existe.
    pub digest: Option<String>,
}

/// Datos del último release publicados por la API de GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub name: String,
    pub html_url: String,
    pub body: String,
    pub assets: Vec<ReleaseAsset>,
}

/// Paquete descargado y verificado listo para aplicar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadedUpdate {
    pub tag: String,
    pub asset_name: String,
    pub path: PathBuf,
    pub sha256: String,
    pub size: u64,
    /// `true` si coincide con el digest `sha256:` publicado por GitHub.
    pub digest_verified: bool,
    /// `true` para ejecutables/instaladores (`.exe` se ejecuta con `/SILENT`; `.cmd`/`.bat`/`.ps1`/`.sh`
    /// también se lanzan mediante el helper); `.zip` portable queda descargado para el usuario.
    pub is_installer: bool,
}

/// Argumentos del helper `--apply-update <ruta> [--after=<pid>]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyUpdateArgs {
    pub path: PathBuf,
    pub after_pid: Option<u32>,
}

/// URL de la API de releases: `RELEASES_API`, o `JUPITER_UPDATE_API` en desarrollo/smoke.
pub fn api_url() -> String {
    match std::env::var("JUPITER_UPDATE_API") {
        Ok(custom) if !custom.trim().is_empty() => custom.trim().to_string(),
        _ => RELEASES_API.to_string(),
    }
}

fn dev_update_api() -> bool {
    std::env::var("JUPITER_UPDATE_API")
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

/// `true` si la URL del asset es del repo en GitHub (`https://github.com/.../releases/download/...`).
pub fn is_trusted_asset_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(ASSET_PREFIX) else {
        return false;
    };
    !rest.is_empty()
        && !rest.contains("..")
        && !rest
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
}

fn asset_url_allowed(url: &str, dev: bool) -> bool {
    is_trusted_asset_url(url)
        || (dev
            && (url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:")))
}

/// Parsea la respuesta JSON de `releases/latest` (usa `serde_json`).
pub fn parse_release(body: &str) -> Result<ReleaseInfo, String> {
    parse_release_lang(body, crate::i18n::spanish())
}

/// Como [`parse_release`] con los errores en el idioma indicado.
pub fn parse_release_lang(
    body: &str,
    lang: crate::i18n::Lang,
) -> Result<ReleaseInfo, String> {
    let value: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| crate::i18n::t(lang, "update.err_bad_json").to_string())?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return Err(crate::i18n::t(lang, "update.err_bad_tag").to_string());
    }
    let name = value
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let html_url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = value
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut assets = Vec::new();
    if let Some(list) = value.get("assets").and_then(|v| v.as_array()) {
        for item in list {
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let url = item
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let size = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            let digest = item
                .get("digest")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| s.starts_with("sha256:") && s.len() == 7 + 64);
            if !name.is_empty() && !url.is_empty() {
                assets.push(ReleaseAsset {
                    name,
                    url,
                    size,
                    digest,
                });
            }
        }
    }
    Ok(ReleaseInfo {
        tag,
        name,
        html_url,
        body,
        assets,
    })
}

fn parse_version(value: &str) -> Option<([u64; 3], String)> {
    let trimmed = value.trim().trim_start_matches(['v', 'V']);
    let without_build = trimmed.split('+').next().unwrap_or(trimmed);
    let (core, pre) = match without_build.split_once('-') {
        Some((core, pre)) => (core, pre.to_string()),
        None => (without_build, String::new()),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let mut nums = [0u64; 3];
    for (i, part) in parts.iter().enumerate() {
        nums[i] = part.parse::<u64>().ok()?;
    }
    Some((nums, pre))
}

fn cmp_prerelease(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if a.is_empty() && b.is_empty() {
        return Ordering::Equal;
    }
    if a.is_empty() {
        return Ordering::Greater;
    }
    if b.is_empty() {
        return Ordering::Less;
    }
    let left: Vec<&str> = a.split('.').collect();
    let right: Vec<&str> = b.split('.').collect();
    for i in 0..left.len().max(right.len()) {
        let (Some(x), Some(y)) = (left.get(i), right.get(i)) else {
            return if left.len() < right.len() {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        };
        match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(nx), Ok(ny)) => {
                if nx != ny {
                    return nx.cmp(&ny);
                }
            }
            (Ok(_), Err(_)) => return Ordering::Less,
            (Err(_), Ok(_)) => return Ordering::Greater,
            (Err(_), Err(_)) => {
                if x != y {
                    return x.cmp(y);
                }
            }
        }
    }
    Ordering::Equal
}

/// `true` si `latest` es una versión publicada más nueva que `current` (semver simple con
/// pre-releases). Misma lógica que el JS de la página, aquí para el aplicador nativo.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let (Some((a, pre_a)), Some((b, pre_b))) = (parse_version(latest), parse_version(current))
    else {
        return false;
    };
    for i in 0..3 {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    cmp_prerelease(&pre_a, &pre_b) == std::cmp::Ordering::Greater
}

/// Elige el asset a descargar: instalador `JupiterRust-setup-*.exe` > `*-portable.zip` >
/// cualquier `.exe` > `.zip` > primero. Solo URLs permitidas (GitHub https; loopback en dev).
pub fn preferred_asset(info: &ReleaseInfo, dev: bool) -> Option<&ReleaseAsset> {
    let allowed: Vec<&ReleaseAsset> = info
        .assets
        .iter()
        .filter(|a| asset_url_allowed(&a.url, dev))
        .collect();
    let find = |pred: &dyn Fn(&str) -> bool| allowed.iter().copied().find(|a| pred(&a.name));
    find(&|n| n.starts_with("JupiterRust-setup-") && n.ends_with(".exe"))
        .or_else(|| find(&|n| n.ends_with("-portable.zip")))
        .or_else(|| find(&|n| n.ends_with(".exe")))
        .or_else(|| find(&|n| n.ends_with(".zip")))
        .or_else(|| allowed.first().copied())
}

/// Nombre de archivo seguro para guardar en disco (sin rutas, controles ni `..`).
pub fn safe_asset_name(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 120 {
        return None;
    }
    if name.contains(['/', '\\', ':'])
        || name.contains("..")
        || name
            .chars()
            .any(|c| c.is_control() || c == '"' || c == '<' || c == '>' || c == '|')
    {
        return None;
    }
    Some(name.to_string())
}

/// SHA-256 en hexadecimal minúscula (con `ring`).
pub fn sha256_hex(data: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, data);
    hex_bytes(digest.as_ref())
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// `true` si `digest` (`sha256:<64 hex>`) coincide con el hash calculado.
pub fn verify_digest(digest: &str, actual_hex: &str) -> bool {
    let Some(expected) = digest.trim().strip_prefix("sha256:") else {
        return false;
    };
    expected.len() == 64 && expected.eq_ignore_ascii_case(actual_hex.trim())
}

/// Carpeta donde se guardan los paquetes descargados por el aplicador nativo.
pub fn updates_dir() -> PathBuf {
    crate::config::data_dir().join("updates")
}

fn http_agent(timeout: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(6)
        .build();
    config.into()
}

fn download_asset_to(
    asset: &ReleaseAsset,
    dest: &Path,
    timeout: Duration,
    lang: crate::i18n::Lang,
) -> Result<(String, u64), String> {
    use ring::digest::{Context, SHA256};
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let agent = http_agent(timeout);
    let mut res = agent
        .get(&asset.url)
        .header("User-Agent", "JupiterRust-updater")
        .call()
        .map_err(|e| tf("update.err_download", &[&e.to_string()]))?;
    if let Some(len) = res.body().content_length() {
        if len > MAX_ASSET_BYTES {
            return Err(tr("update.err_too_big").to_string());
        }
    }
    let mut file = std::fs::File::create(dest)
        .map_err(|_| tr("update.err_create_file").to_string())?;
    let mut reader = res.body_mut().as_reader();
    let mut ctx = Context::new(&SHA256);
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(_) => {
                let _ = std::fs::remove_file(dest);
                return Err(tr("update.err_network").to_string());
            }
        };
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > MAX_ASSET_BYTES {
            drop(file);
            let _ = std::fs::remove_file(dest);
            return Err(tr("update.err_too_big").to_string());
        }
        ctx.update(&buf[..n]);
        if file.write_all(&buf[..n]).is_err() {
            drop(file);
            let _ = std::fs::remove_file(dest);
            return Err(tr("update.err_write").to_string());
        }
    }
    let _ = file.flush();
    Ok((hex_bytes(ctx.finish().as_ref()), total))
}

/// Consulta el último release, comprueba que es más nuevo que `current_version`, elige el mejor
/// asset, lo descarga en `<datos>/updates/` y verifica el digest SHA-256 si GitHub lo publica.
pub fn download_latest(current_version: &str) -> Result<DownloadedUpdate, String> {
    download_latest_lang(current_version, crate::i18n::spanish())
}

/// Como [`download_latest`] con los errores en el idioma indicado.
pub fn download_latest_lang(
    current_version: &str,
    lang: crate::i18n::Lang,
) -> Result<DownloadedUpdate, String> {
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let api = api_url();
    let dev = dev_update_api();
    let agent = http_agent(Duration::from_secs(30));
    let mut res = match agent
        .get(&api)
        .header("User-Agent", &format!("JupiterRust/{current_version}"))
        .header("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(res) => res,
        Err(ureq::Error::StatusCode(404)) => {
            return Err(tr("update.err_no_releases").to_string())
        }
        Err(err) => {
            return Err(tf("update.err_query", &[&err.to_string()]))
        }
    };
    let body = res
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_string()
        .map_err(|_| tr("update.err_body").to_string())?;
    let info = parse_release_lang(&body, lang)?;
    if !is_newer_version(&info.tag, current_version) {
        return Err(tf(
            "update.err_up_to_date",
            &[current_version, &info.tag],
        ));
    }
    let asset = preferred_asset(&info, dev)
        .ok_or_else(|| tr("update.err_no_asset").to_string())?
        .clone();
    if !asset_url_allowed(&asset.url, dev) {
        return Err(tr("update.err_asset_url").to_string());
    }
    let name = safe_asset_name(&asset.name)
        .ok_or_else(|| tr("update.err_asset_name").to_string())?;
    let dir = updates_dir();
    std::fs::create_dir_all(&dir).map_err(|_| tr("update.err_updates_dir").to_string())?;
    let dest = dir.join(&name);
    let (sha256, size) = download_asset_to(&asset, &dest, Duration::from_secs(600), lang)?;
    let digest_verified = match &asset.digest {
        Some(expected) => {
            if !verify_digest(expected, &sha256) {
                let _ = std::fs::remove_file(&dest);
                return Err(tr("update.err_digest_mismatch").to_string());
            }
            true
        }
        None => false,
    };
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    let is_installer = matches!(ext.as_str(), "exe" | "cmd" | "bat" | "ps1" | "sh");
    Ok(DownloadedUpdate {
        tag: info.tag,
        asset_name: name,
        path: dest,
        sha256,
        size,
        digest_verified,
        is_installer,
    })
}

/// Parsea `--apply-update <ruta>` y `--after=<pid>` (helper de actualización). Pura y testeable.
pub fn parse_update_args(args: impl IntoIterator<Item = String>) -> Option<ApplyUpdateArgs> {
    let args: Vec<String> = args.into_iter().collect();
    let mut path: Option<PathBuf> = None;
    let mut after_pid: Option<u32> = None;
    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--apply-update" {
            if let Some(value) = args.get(i + 1) {
                if !value.starts_with("--") {
                    path = Some(PathBuf::from(value));
                    i += 1;
                }
            }
        } else if let Some(value) = arg.strip_prefix("--apply-update=") {
            if !value.is_empty() {
                path = Some(PathBuf::from(value));
            }
        } else if let Some(value) = arg.strip_prefix("--after=") {
            after_pid = value.parse::<u32>().ok();
        } else if arg == "--after" {
            if let Some(value) = args.get(i + 1) {
                after_pid = value.parse::<u32>().ok();
                i += 1;
            }
        }
        i += 1;
    }
    path.filter(|p| !p.as_os_str().is_empty())
        .map(|path| ApplyUpdateArgs { path, after_pid })
}

const STATUS_STYLE: &str = r#"
.shell{max-width:820px}
.card{padding:26px 28px;margin-bottom:14px}
.spinner{width:34px;height:34px;border-radius:50%;border:3px solid rgba(var(--accent-rgb),.25);border-top-color:var(--accent-text);animation:jspin .9s linear infinite;margin-bottom:16px}
@keyframes jspin{to{transform:rotate(360deg)}}
.status-title{margin:0 0 8px;font-size:20px;font-weight:750;color:var(--text-strong)}
.status-text{margin:0 0 16px;color:var(--muted);font-size:13px;line-height:1.55;overflow-wrap:anywhere}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:13px;font-weight:600;overflow-wrap:anywhere}
.notice.err{border-color:rgba(255,180,120,.32);background:rgba(255,180,120,.09);color:#ffe0b8}
.btn{display:inline-flex;align-items:center;gap:8px;height:38px;padding:0 15px;border-radius:11px;border:1px solid rgba(var(--accent-rgb),.32);font-size:12.5px;font-weight:700;text-decoration:none;color:var(--accent-text);background:rgba(var(--accent-rgb),.10);font-family:inherit}
.btn:hover{background:rgba(var(--accent-rgb),.18);color:#fff}
code{font-family:ui-monospace,Consolas,monospace;font-size:12px;overflow-wrap:anywhere}
"#;

fn status_page(
    eyebrow: &str,
    title: &str,
    body_html: &str,
    cfg: &Config,
    brand_tag: &str,
) -> String {
    let lang = cfg.lang();
    let mut html = String::with_capacity(2048);
    html.push_str(&crate::page_theme::page_start_config(
        crate::i18n::t(lang, "update.title"),
        STATUS_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">");
    html.push_str(eyebrow);
    html.push_str("</p><h1>");
    html.push_str(title);
    html.push_str("</h1></div></header><section class=\"card\">");
    html.push_str(body_html);
    html.push_str("</section></main></body></html>");
    html
}

/// Página de progreso mientras el hilo nativo descarga y verifica la actualización.
pub fn render_progress_page(cfg: &Config, brand_tag: &str) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let body = format!(
        "<div class=\"spinner\" aria-hidden=\"true\"></div><p class=\"status-title\">{}</p><p class=\"status-text\">{}</p>",
        escape_html(tr("update.progress_title")),
        escape_html(tr("update.progress_text"))
    );
    status_page(tr("update.eyebrow"), tr("update.title"), &body, cfg, brand_tag)
}

/// URL `data:` de la página de progreso de la actualización.
pub fn page_url_progress(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_progress_page(cfg, brand_tag))
}

/// Página con el resultado (éxito o error) del aplicador nativo.
pub fn render_result_page(notice: &str, is_error: bool, cfg: &Config, brand_tag: &str) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let mut body = String::new();
    body.push_str(&format!(
        "<p class=\"notice{}\" role=\"status\">{}</p>",
        if is_error { " err" } else { "" },
        escape_html(notice.trim())
    ));
    body.push_str(&format!(
        "<p class=\"status-text\">{}</p><a class=\"btn\" href=\"{OPEN_URL}\">{}</a>",
        escape_html(tr("update.result_hint")),
        escape_html(tr("update.result_back"))
    ));
    status_page(tr("update.eyebrow"), tr("update.title"), &body, cfg, brand_tag)
}

/// URL `data:` con el resultado del aplicador nativo.
pub fn page_url_result(notice: &str, is_error: bool, cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_result_page(notice, is_error, cfg, brand_tag))
}

/// `true` si la URL es la acción interna de instalar la actualización con el aplicador nativo.
pub fn is_install_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(INSTALL_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_shows_version_links_and_embedded_check_script() {
        let cfg = Config::default();
        let html = render_page("0.1.0", &cfg, "Rust · CEF");
        assert!(html.contains("<title>Actualizaciones</title>"));
        assert!(html.contains("id=\"current-version\">0.1.0</span>"));
        assert!(html.contains("id=\"check\""));
        assert!(html.contains("id=\"result\""));
        assert!(html.contains(RELEASES_PAGE));
        assert!(html.contains("JupiterRust-setup-X.Y.Z.exe"));
        assert!(html.contains("portable.zip"));
        assert!(html.contains("SHA-256"));
        assert!(html.contains("certutil -hashfile"));
        assert!(html.contains("Rust · CEF"));
        let script = SCRIPT
            .replace("__API__", &format!("\"{RELEASES_API}\""))
            .replace("__REL__", &format!("\"{RELEASES_PAGE}\""))
            .replace("__INSTALL__", &format!("\"{INSTALL_URL}\""));
        assert!(html.contains(&script));
        assert!(html.contains("\"https://api.github.com/repos/gabrielmolletones19-star/jupiter-rs/releases/latest\""));
        assert!(html.contains("function isNewer"));
        assert!(html.contains("function pickAsset"));
        assert!(html.contains("fetch(API"));
        assert!(html.contains("Instalar automáticamente"));
        assert!(html.contains(INSTALL_URL));
        assert!(html.contains("aplicador nativo"));
        assert!(!script.contains("</script"));
        assert!(!html.contains("__API__"));
        assert!(!html.contains("__REL__"));
        assert!(!html.contains("__INSTALL__"));
    }

    #[test]
    fn render_escapes_current_version() {
        let html = render_page("  <b>0.2.0 & \"x\"</b>  ", &Config::default(), "CEF");
        assert!(html.contains("id=\"current-version\">&lt;b&gt;0.2.0 &amp; &quot;x&quot;&lt;/b&gt;</span>"));
        assert!(!html.contains("<b>0.2.0"));
    }

    #[test]
    fn api_and_page_constants_are_public_https_github_urls() {
        assert!(RELEASES_API.starts_with("https://api.github.com/repos/"));
        assert!(RELEASES_API.ends_with("/releases/latest"));
        assert!(RELEASES_PAGE.starts_with("https://github.com/"));
        assert!(RELEASES_PAGE.ends_with("/releases"));
        assert!(OPEN_URL.starts_with("https://jupiter.invalid/"));
        assert_ne!(TITLE, "");
        let url = page_url("0.1.0", &Config::default(), "Rust · CEF");
        assert!(url.starts_with("data:text/html;charset=utf-8,"));
        assert!(INSTALL_URL.starts_with("https://jupiter.invalid/"));
    }

    #[test]
    fn parse_release_and_semver_comparison_match_the_page_logic() {
        let body = r#"{
          "tag_name": "v0.2.0-beta.1",
          "name": "Jupiter Rust 0.2.0-beta.1",
          "html_url": "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0-beta.1",
          "body": "Notas\n- Arreglos",
          "assets": [
            {"name": "notas.txt", "browser_download_url": "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.0-beta.1/notas.txt", "size": 10},
            {"name": "JupiterRust-0.2.0-portable.zip", "browser_download_url": "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.0-beta.1/JupiterRust-0.2.0-portable.zip", "size": 197342547, "digest": "sha256:ABC"},
            {"name": "JupiterRust-setup-0.2.0.exe", "browser_download_url": "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.0-beta.1/JupiterRust-setup-0.2.0.exe", "size": 197000000, "digest": "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}
          ]
        }"#;
        let info = parse_release(body).unwrap();
        assert_eq!(info.tag, "v0.2.0-beta.1");
        assert_eq!(info.name, "Jupiter Rust 0.2.0-beta.1");
        assert_eq!(info.assets.len(), 3);
        assert_eq!(info.assets[1].digest, None);
        assert_eq!(
            info.assets[2].digest.as_deref(),
            Some("sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert!(parse_release("{}").is_err());
        assert!(parse_release("no json").is_err());
        assert_eq!(
            preferred_asset(&info, false).unwrap().name,
            "JupiterRust-setup-0.2.0.exe"
        );
        let empty = parse_release(r#"{"tag_name":"v0.2.0","name":"x","assets":[]}"#).unwrap();
        assert!(preferred_asset(&empty, false).is_none());

        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(is_newer_version("0.10.0", "0.9.9"));
        assert!(is_newer_version("0.1.0", "0.1.0-beta.1"));
        assert!(!is_newer_version("0.1.0-beta.1", "0.1.0"));
        assert!(is_newer_version("0.1.0-beta.10", "0.1.0-beta.2"));
        assert!(is_newer_version("0.1.0-rc.1", "0.1.0-beta.2"));
        assert!(!is_newer_version("basura", "0.1.0"));
        assert!(!is_newer_version("0.1.0", "basura"));
    }

    #[test]
    fn asset_selection_only_accepts_trusted_urls_and_safe_names() {
        let trusted = "https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v1/JupiterRust-1.0-portable.zip";
        assert!(is_trusted_asset_url(trusted));
        assert!(!is_trusted_asset_url("http://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v1/x.zip"));
        assert!(!is_trusted_asset_url("https://github.com/otro/repo/releases/download/v1/x.zip"));
        assert!(!is_trusted_asset_url("https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v1/../x"));
        assert!(!is_trusted_asset_url("https://evil.com/github.com/x"));
        let mk = |name: &str, url: &str| ReleaseAsset {
            name: name.to_string(),
            url: url.to_string(),
            size: 1,
            digest: None,
        };
        let info = ReleaseInfo {
            tag: "v1".to_string(),
            name: String::new(),
            html_url: String::new(),
            body: String::new(),
            assets: vec![
                mk("JupiterRust-setup-1.0.exe", "https://evil.example/setup.exe"),
                mk("JupiterRust-1.0-portable.zip", "https://evil.example/portable.zip"),
                mk("JupiterRust-1.0-portable.zip", trusted),
                mk("JupiterRust-setup-1.0.exe", "http://127.0.0.1:8124/setup.exe"),
            ],
        };
        assert_eq!(preferred_asset(&info, false).unwrap().url, trusted);
        assert_eq!(
            preferred_asset(&info, true).unwrap().url,
            "http://127.0.0.1:8124/setup.exe"
        );
        assert_eq!(
            safe_asset_name("JupiterRust-setup-0.2.0.exe").as_deref(),
            Some("JupiterRust-setup-0.2.0.exe")
        );
        for bad in ["", " ", "../x.exe", "a/b.exe", "a\\b.exe", "C:x.exe", "a..b", "a\"b.exe"] {
            assert!(safe_asset_name(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn sha256_and_digest_verification_use_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let digest = "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD";
        assert!(verify_digest(digest, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert!(verify_digest(digest, "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"));
        assert!(!verify_digest(digest, "0000000000000000000000000000000000000000000000000000000000000000"));
        assert!(!verify_digest("md5:abc", "abc"));
        assert!(!verify_digest("sha256:corto", "abc"));
    }

    #[test]
    fn apply_update_args_parse_path_after_pid_and_ignore_others() {
        let args = |v: &[&str]| parse_update_args(v.iter().map(|s| s.to_string()));
        let parsed = args(&["--apply-update", "C:\\datos\\setup.exe", "--after=1234", "https://x"]).unwrap();
        assert_eq!(parsed.path, PathBuf::from("C:\\datos\\setup.exe"));
        assert_eq!(parsed.after_pid, Some(1234));
        let parsed = args(&["--apply-update=foo.zip", "--after", "99"]).unwrap();
        assert_eq!(parsed.path, PathBuf::from("foo.zip"));
        assert_eq!(parsed.after_pid, Some(99));
        let parsed = args(&["--apply-update", "setup.exe"]).unwrap();
        assert_eq!(parsed.after_pid, None);
        assert!(args(&["--apply-update"]).is_none());
        assert!(args(&["--apply-update", "--after=1"]).is_none());
        assert!(args(&["--url", "https://example.com"]).is_none());
    }

    #[test]
    fn progress_and_result_pages_render_spinner_notice_and_link() {
        let cfg = Config::default();
        let progress = render_progress_page(&cfg, "CEF");
        assert!(progress.contains("class=\"spinner\""));
        assert!(progress.contains("Descargando actualización"));
        assert!(progress.contains("SHA-256"));
        let ok = render_result_page("Listo <ok>", false, &cfg, "CEF");
        assert!(ok.contains("class=\"notice\" role=\"status\">Listo &lt;ok&gt;</p>"));
        assert!(ok.contains(&format!("href=\"{OPEN_URL}\"")));
        assert!(!ok.contains("notice err"));
        let err = render_result_page("Falló & mal", true, &cfg, "CEF");
        assert!(err.contains("class=\"notice err\" role=\"status\">Falló &amp; mal</p>"));
        assert!(page_url_progress(&cfg, "CEF").starts_with("data:text/html;charset=utf-8,"));
        assert!(page_url_result("x", true, &cfg, "CEF").starts_with("data:text/html;charset=utf-8,"));
        assert!(is_install_action(INSTALL_URL));
        assert!(is_install_action("https://jupiter.invalid/update/install?tag=v1"));
        assert!(!is_install_action("https://jupiter.invalid/update/installer"));
        assert!(!is_install_action(OPEN_URL));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config::default();
        cfg.language = "en".to_string();
        let html = render_page("0.2.0", &cfg, "CEF");
        assert!(html.contains("<title>Updates</title>"));
        assert!(html.contains("Check for update"));
        assert!(html.contains("\"update.js.install_btn\":\"Install automatically\""));
        let err = parse_release_lang("{}", crate::i18n::english()).unwrap_err();
        assert!(err.contains("valid version tag"));
        let progress = render_progress_page(&cfg, "CEF");
        assert!(progress.contains("Downloading update"));
        let result = render_result_page("Done", false, &cfg, "CEF");
        assert!(result.contains("Back to Updates"));
        cfg.language = "ru".to_string();
        let ru = render_page("0.2.0", &cfg, "CEF");
        assert!(ru.contains("<title>Обновления</title>"));
        assert!(ru.contains("Проверить обновления"));
        let err_ru = parse_release_lang("nope", crate::i18n::by_code("ru").unwrap()).unwrap_err();
        assert!(err_ru.contains("JSON"));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in UPDATE_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }
}
