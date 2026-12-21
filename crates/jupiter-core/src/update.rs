//! Página interna de Actualizaciones: comprueba GitHub Releases de Jupiter Rust.
//!
//! La página es HTML/JS autocontenido (`data:`) como el resto de páginas internas. Al abrirse
//! (o al pulsar «Volver a comprobar») consulta la API pública de GitHub Releases del repo,
//! compara la etiqueta con la versión instalada y, si hay una nueva, enlaza el instalador o
//! el portable publicados para que los descargue el gestor nativo de descargas. No envía
//! datos del usuario ni consulta nada hasta que se abre la página.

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
  var API = __API__;
  var REL = __REL__;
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
    btn.textContent = 'Buscando…';
    status.textContent = 'Consultando GitHub Releases…';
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
          var box = show('', 'Todavía no hay releases publicadas', 'Cuando se publique la primera versión aparecerá aquí. Mientras tanto puedes ver el repositorio en GitHub.');
          var actions = el('div', 'result-actions');
          addLink(actions, REL, 'link', 'Ver releases en GitHub');
          box.appendChild(actions);
          return;
        }
        var tag = String(rel.tag_name || '').trim();
        var name = String(rel.name || tag || '').trim();
        if (!tag) {
          var bad = show('err', 'El release no trae una etiqueta de versión válida');
          var a1 = el('div', 'result-actions');
          addLink(a1, REL, 'link', 'Ver releases en GitHub');
          bad.appendChild(a1);
          return;
        }
        if (!isNewer(tag, current)) {
          var up = show('', 'Estás al día', 'Tienes la versión ' + current + ' y la última publicada es ' + tag + '.');
          if (rel.html_url && trusted(rel.html_url)) {
            var a2 = el('div', 'result-actions');
            addLink(a2, rel.html_url, 'link', 'Ver notas en GitHub');
            up.appendChild(a2);
          }
          return;
        }
        var newBox = show('new', 'Nueva versión disponible: ' + (name || tag), 'Instalada: ' + current + ' · Última publicada: ' + tag);
        var asset = pickAsset(rel.assets);
        var actions2 = el('div', 'result-actions');
        if (asset) {
          var dl = addLink(actions2, asset.browser_download_url, 'btn', 'Descargar ' + asset.name + ' (' + sizeText(asset.size) + ')');
          dl.setAttribute('download', '');
        } else {
          actions2.appendChild(el('span', 'result-text', 'El release no trae instalador ni portable publicados.'));
        }
        if (rel.html_url && trusted(rel.html_url)) {
          addLink(actions2, rel.html_url, 'link', 'Ver en GitHub');
        }
        newBox.appendChild(actions2);
        if (asset && typeof asset.digest === 'string' && asset.digest.indexOf('sha256:') === 0) {
          var dg = el('p', 'digest', 'SHA-256: ');
          dg.appendChild(el('code', '', asset.digest.slice(7)));
          dg.appendChild(document.createTextNode(' · verifica con certutil -hashfile archivo SHA256'));
          newBox.appendChild(dg);
        }
        if (rel.body && String(rel.body).trim()) {
          newBox.appendChild(el('pre', 'notes', String(rel.body).trim()));
        }
      })
      .catch(function () {
        status.textContent = '';
        var err = show('err', 'No se pudo consultar GitHub', 'Revisa la conexión (o si un firewall bloquea api.github.com) y vuelve a intentarlo. La página solo consulta la API pública al abrirse o al pulsar el botón.');
        var a3 = el('div', 'result-actions');
        addLink(a3, REL, 'link', 'Abrir releases en GitHub');
        err.appendChild(a3);
      })
      .then(function () {
        btn.disabled = false;
        btn.textContent = 'Volver a comprobar';
      });
  }
  btn.addEventListener('click', check);
  check();
})();
"#;

/// Genera el HTML de la página de actualizaciones (función pura para pruebas).
pub fn render_page(current_version: &str, cfg: &Config, brand_tag: &str) -> String {
    let mut html = String::with_capacity(8192);
    html.push_str(&crate::page_theme::page_start_config(
        TITLE,
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"page-head\"><div><p class=\"eyebrow\">Sistema</p><h1>Actualizaciones</h1><p class=\"subtitle\">Comprueba si hay una versión nueva de Jupiter Rust publicada en GitHub Releases.</p></div></header>");

    html.push_str("<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">");
    html.push_str(ICON_UPDATE);
    html.push_str("</span><h2>Versión instalada</h2></div><div class=\"row\"><span class=\"label\"><strong>Jupiter Rust</strong><small>La comprobación consulta la API pública de GitHub al abrir esta página o al pulsar el botón; no envía datos tuyos.</small></span><span class=\"opts\"><span class=\"version\" id=\"current-version\">");
    html.push_str(&escape_html(current_version.trim()));
    html.push_str("</span><button id=\"check\" class=\"btn\" type=\"button\">Buscar actualización</button></span></div><p class=\"status\" id=\"status\" role=\"status\" aria-live=\"polite\"></p><div class=\"result\" id=\"result\" aria-live=\"polite\"></div></section>");

    html.push_str("<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">");
    html.push_str(ICON_UPDATE);
    html.push_str("</span><h2>Descarga e instalación</h2></div><div class=\"row\"><span class=\"label\"><strong>Instalador o portable</strong><small>Los paquetes se publican en GitHub Releases: instalador Inno Setup (<code>JupiterRust-setup-X.Y.Z.exe</code>) o portable (<code>JupiterRust-X.Y.Z-portable.zip</code>). El instalador se ejecuta y actualiza; el portable se descomprime y conserva sus datos en <code>data\\</code>. Si el archivo trae digest SHA-256, la página lo muestra para que verifiques la descarga.</small></span><span class=\"opts\"><a class=\"link\" href=\"");
    html.push_str(RELEASES_PAGE);
    html.push_str("\">Todos los releases</a></span></div></section>");

    html.push_str("<footer class=\"footer\"><p class=\"hint\">También puedes abrir esta página desde <kbd>Ctrl</kbd> + <kbd>K</kbd> → Actualizaciones o desde el pie de Ajustes.</p></footer>");
    html.push_str("</main><script>");
    let script = SCRIPT
        .replace("__API__", &format!("\"{RELEASES_API}\""))
        .replace("__REL__", &format!("\"{RELEASES_PAGE}\""));
    html.push_str(&script);
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página de actualizaciones.
pub fn page_url(current_version: &str, cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(current_version, cfg, brand_tag))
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
            .replace("__REL__", &format!("\"{RELEASES_PAGE}\""));
        assert!(html.contains(&script));
        assert!(html.contains("\"https://api.github.com/repos/gabrielmolletones19-star/jupiter-rs/releases/latest\""));
        assert!(html.contains("function isNewer"));
        assert!(html.contains("function pickAsset"));
        assert!(html.contains("fetch(API"));
        assert!(!script.contains("</script"));
        assert!(!html.contains("__API__"));
        assert!(!html.contains("__REL__"));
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
    }
}
