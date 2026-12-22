//! Marcadores persistentes en Rust y página interna (`Ctrl+Mayús+O`).
//!
//! Archivo: `<data_dir>/bookmarks.txt`, una línea por marcador:
//!   `segundos_unix<TAB>url<TAB>título`
//! La barra de herramientas usa la estrella (`Ctrl+D`) para añadir/quitar el marcador de la
//! pestaña activa. La página de marcadores es HTML autocontenido con búsqueda instantánea.

use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::{self, Config};

const MAX_BOOKMARKS: usize = 1000;
const MAX_IMPORT_BYTES: u64 = 8 * 1024 * 1024;
pub const TITLE: &str = "Marcadores";
/// URL interna que dispara el diálogo nativo de importación (archivo HTML de marcadores).
pub const IMPORT_URL: &str = "https://jupiter.invalid/bookmarks/import";

/// `true` si la URL es la acción interna de importar marcadores desde un archivo HTML.
pub fn is_import_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(IMPORT_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
    pub added_at: u64,
}

static BOOKMARKS: OnceLock<Mutex<Vec<Bookmark>>> = OnceLock::new();

fn bookmarks_lock() -> &'static Mutex<Vec<Bookmark>> {
    BOOKMARKS.get_or_init(|| Mutex::new(load_file()))
}

fn bookmarks_file() -> std::path::PathBuf {
    config::data_dir().join("bookmarks.txt")
}

fn is_web_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_file() -> Vec<Bookmark> {
    let Ok(text) = std::fs::read_to_string(bookmarks_file()) else {
        return Vec::new();
    };
    parse_bookmarks(&text)
}

fn save_locked(bookmarks: &[Bookmark]) {
    let dir = config::data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(bookmarks_file(), format_bookmarks(bookmarks));
}

fn clean_field(s: &str) -> String {
    s.replace(['\n', '\r', '\t'], " ")
}

fn format_bookmarks(bookmarks: &[Bookmark]) -> String {
    let mut out = String::new();
    for bookmark in bookmarks {
        out.push_str(&format!(
            "{}\t{}\t{}\n",
            bookmark.added_at,
            clean_field(&bookmark.url),
            clean_field(&bookmark.title)
        ));
    }
    out
}

fn parse_bookmarks(text: &str) -> Vec<Bookmark> {
    let mut bookmarks: Vec<Bookmark> = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, '\t');
        let Some(ts) = parts.next().and_then(|v| v.parse::<u64>().ok()) else {
            continue;
        };
        let Some(url) = parts.next().map(str::trim) else {
            continue;
        };
        if !is_web_url(url) || bookmarks.iter().any(|b| b.url == url) {
            continue;
        }
        let title = parts.next().unwrap_or("").trim();
        bookmarks.push(Bookmark {
            url: url.to_string(),
            title: title.to_string(),
            added_at: ts,
        });
    }
    if bookmarks.len() > MAX_BOOKMARKS {
        let excess = bookmarks.len() - MAX_BOOKMARKS;
        bookmarks.drain(0..excess);
    }
    bookmarks
}

/// Lista de marcadores en orden de inserción.
pub fn all() -> Vec<Bookmark> {
    let Ok(bookmarks) = bookmarks_lock().lock() else {
        return Vec::new();
    };
    bookmarks.clone()
}

/// ¿La URL está en marcadores?
pub fn contains(url: &str) -> bool {
    let Ok(bookmarks) = bookmarks_lock().lock() else {
        return false;
    };
    bookmarks.iter().any(|bookmark| bookmark.url == url)
}

/// Añade o quita un marcador. Devuelve si quedó marcado (`true`) o desmarcado (`false`).
pub fn toggle(url: &str, title: &str) -> bool {
    if !is_web_url(url) {
        return false;
    }
    let Ok(mut bookmarks) = bookmarks_lock().lock() else {
        return false;
    };
    if bookmarks.iter().any(|bookmark| bookmark.url == url) {
        bookmarks.retain(|bookmark| bookmark.url != url);
        save_locked(&bookmarks);
        return false;
    }
    bookmarks.push(Bookmark {
        url: url.to_string(),
        title: title.trim().to_string(),
        added_at: now_secs(),
    });
    if bookmarks.len() > MAX_BOOKMARKS {
        let excess = bookmarks.len() - MAX_BOOKMARKS;
        bookmarks.drain(0..excess);
    }
    save_locked(&bookmarks);
    true
}

/// Actualiza el título del marcador de una URL (cuando llega `on_title_change`).
pub fn update_title(url: &str, title: &str) {
    let title = title.trim();
    if title.is_empty() || !is_web_url(url) {
        return;
    }
    let Ok(mut bookmarks) = bookmarks_lock().lock() else {
        return;
    };
    let Some(bookmark) = bookmarks.iter_mut().find(|bookmark| bookmark.url == url) else {
        return;
    };
    if bookmark.title == title {
        return;
    }
    bookmark.title = title.to_string();
    save_locked(&bookmarks);
}

/// Extrae el valor de un atributo HTML (`href="..."`, `href='...'` o sin comillas) dentro de
/// una etiqueta, sin distinguir mayúsculas. Devuelve el texto tal cual (sin decodificar entidades).
fn attr_value(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while let Some(rel) = lower[i..].find(name) {
        let pos = i + rel;
        let before_ok = pos == 0 || matches!(bytes[pos - 1], b' ' | b'\t' | b'\n' | b'\r' | b'/');
        let after = pos + name.len();
        let after_ok = after >= bytes.len()
            || matches!(bytes[after], b'=' | b' ' | b'\t' | b'\n' | b'\r');
        if before_ok && after_ok {
            let mut j = after;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) == Some(&b'=') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if let Some(&quote) = bytes.get(j) {
                    if quote == b'"' || quote == b'\'' {
                        let start = j + 1;
                        let end = tag[start..].find(quote as char)? + start;
                        return Some(tag[start..end].to_string());
                    }
                    let end = tag[j..]
                        .find(|c: char| c.is_ascii_whitespace())
                        .map(|r| j + r)
                        .unwrap_or(tag.len());
                    return Some(tag[j..end].to_string());
                }
            }
        }
        i = after.max(pos + 1);
        if i >= lower.len() {
            break;
        }
    }
    None
}

fn decode_html_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let Some(semi) = after.find(';').filter(|&s| s <= 12) else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..semi];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            "aacute" => Some('á'),
            "eacute" => Some('é'),
            "iacute" => Some('í'),
            "oacute" => Some('ó'),
            "uacute" => Some('ú'),
            "ntilde" => Some('ñ'),
            "Aacute" => Some('Á'),
            "Eacute" => Some('É'),
            "Iacute" => Some('Í'),
            "Oacute" => Some('Ó'),
            "Uacute" => Some('Ú'),
            "Ntilde" => Some('Ñ'),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "hellip" => Some('…'),
            "laquo" => Some('«'),
            "raquo" => Some('»'),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(ch) = decoded {
            out.push(ch);
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Quita etiquetas HTML simples (`<b>`, `<img …>`) del texto de un título.
fn strip_tags(text: &str) -> String {
    if !text.contains('<') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    for ch in text.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Parsea un archivo de marcadores en formato Netscape/Chromium (el HTML que exportan
/// Chrome, Edge y Firefox) a pares `(url, título)` web (`http`/`https`), sin duplicados.
pub fn parse_netscape_html(html: &str) -> Vec<(String, String)> {
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cursor = 0usize;
    while cursor < lower.len() {
        let Some(rel) = lower[cursor..].find("<a") else {
            break;
        };
        let start = cursor + rel;
        let after = start + 2;
        let next = lower.as_bytes().get(after).copied().unwrap_or(b' ');
        if !matches!(next, b' ' | b'\t' | b'\n' | b'\r' | b'>') {
            cursor = after;
            continue;
        }
        let Some(tag_rel_end) = lower[after..].find('>') else {
            break;
        };
        let tag_end = after + tag_rel_end;
        let attrs = &html[after..tag_end];
        let url = attr_value(attrs, "href")
            .map(|raw| decode_html_entities(raw.trim()))
            .unwrap_or_default();
        let (title, next_cursor) = match lower[tag_end + 1..].find("</a>") {
            Some(close_rel) => {
                let close_start = tag_end + 1 + close_rel;
                let text = &html[tag_end + 1..close_start];
                (
                    decode_html_entities(&strip_tags(text))
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" "),
                    close_start + 4,
                )
            }
            None => (String::new(), tag_end + 1),
        };
        cursor = next_cursor;
        if !is_web_url(&url) || out.iter().any(|(u, _)| u == &url) {
            continue;
        }
        out.push((url, title));
        if out.len() >= MAX_BOOKMARKS {
            break;
        }
    }
    out
}

/// Fusiona marcadores importados con los existentes (sin duplicados por URL, respetando el
/// tope). Devuelve `(añadidos, omitidos)`. Pura para pruebas.
pub fn merge_imported(
    existing: &mut Vec<Bookmark>,
    incoming: &[(String, String)],
    now: u64,
) -> (usize, usize) {
    let mut added = 0usize;
    let mut skipped = 0usize;
    for (index, (raw_url, raw_title)) in incoming.iter().enumerate() {
        let url = raw_url.trim();
        if !is_web_url(url) || existing.iter().any(|bookmark| bookmark.url == url) {
            skipped += 1;
            continue;
        }
        if existing.len() >= MAX_BOOKMARKS {
            skipped += 1;
            continue;
        }
        let title = clean_field(raw_title.trim());
        existing.push(Bookmark {
            url: url.to_string(),
            title: title.trim().to_string(),
            added_at: now.saturating_add(index as u64),
        });
        added += 1;
    }
    (added, skipped)
}

/// Importa marcadores desde el HTML Netscape/Chromium al archivo de marcadores.
/// Devuelve `(añadidos, omitidos)`.
pub fn import_html(html: &str) -> (usize, usize) {
    let incoming = parse_netscape_html(html);
    let Ok(mut bookmarks) = bookmarks_lock().lock() else {
        return (0, incoming.len());
    };
    let (added, skipped) = merge_imported(&mut bookmarks, &incoming, now_secs());
    if added > 0 {
        save_locked(&bookmarks);
    }
    (added, skipped)
}

/// Importa marcadores desde un archivo HTML local (exportado de Chrome, Edge o Firefox).
pub fn import_file(path: &std::path::Path) -> Result<(usize, usize), String> {
    let meta = std::fs::metadata(path).map_err(|_| "no se pudo abrir el archivo".to_string())?;
    if meta.len() > MAX_IMPORT_BYTES {
        return Err("el archivo supera 8 MB".to_string());
    }
    let html = std::fs::read_to_string(path)
        .map_err(|_| "el archivo no es texto UTF-8 legible".to_string())?;
    Ok(import_html(&html))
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

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split('/')
        .next()
        .unwrap_or(rest)
        .trim_start_matches("www.")
        .to_string()
}

const PAGE_STYLE: &str = r#"
.entry{display:grid;grid-template-columns:36px minmax(0,1fr);align-items:center;gap:14px;padding:12px;border-radius:13px;border:1px solid transparent;transition:background .15s,border-color .15s}
.entry+.entry{margin-top:2px}
.entry:hover{background:rgba(255,255,255,.035);border-color:rgba(255,255,255,.06)}
.entry a{min-width:0;display:flex;flex-direction:column;gap:3px;text-decoration:none;color:var(--text)}
.entry a:hover .title{color:#ffe0ad}
.badge{width:34px;height:34px;border-radius:11px;display:grid;place-items:center;font-weight:750;font-size:13px;color:#2a1608;background:linear-gradient(135deg,#ffe0ad,#ff9d6c);box-shadow:0 5px 16px rgba(232,149,74,.20)}
.title{font-weight:650;font-size:14.5px;color:var(--text-strong);overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.url{color:var(--muted);font-size:12.5px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.head-actions{display:flex;align-items:center;gap:12px;flex-wrap:wrap;justify-content:flex-end;flex:1}
.import-btn{display:inline-flex;align-items:center;gap:8px;height:42px;padding:0 14px;border-radius:13px;font-size:12.5px;font-weight:700;text-decoration:none;color:var(--accent-text);background:rgba(var(--accent-rgb),.12);border:1px solid rgba(var(--accent-rgb),.32);transition:background .15s,border-color .15s}
.import-btn:hover{background:rgba(var(--accent-rgb),.20);border-color:rgba(var(--accent-rgb),.55);color:#fff}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:12.5px;font-weight:600}
"#;

fn initial_of(text: &str) -> String {
    text.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_string())
}

/// Genera el HTML de la página de marcadores (función pura para pruebas).
pub fn render_page(bookmarks: &[Bookmark], cfg: &Config, brand_tag: &str) -> String {
    render_page_with_notice(bookmarks, cfg, brand_tag, None)
}

/// Igual que `render_page` pero con un aviso opcional (p. ej. resultado de una importación).
pub fn render_page_with_notice(
    bookmarks: &[Bookmark],
    cfg: &Config,
    brand_tag: &str,
    notice: Option<&str>,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(2048 + bookmarks.len() * 260);
    html.push_str(&crate::page_theme::page_start_config(
        tr("bookmarks.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">",
        escape_html(tr("bookmarks.eyebrow")),
        escape_html(tr("bookmarks.title"))
    ));
    if bookmarks.is_empty() {
        html.push_str(&escape_html(tr("bookmarks.subtitle_empty")));
    } else if bookmarks.len() == 1 {
        html.push_str(&escape_html(&tf("bookmarks.subtitle_one", &["1"])));
    } else {
        html.push_str(&escape_html(&tf(
            "bookmarks.subtitle_many",
            &[&bookmarks.len().to_string()],
        )));
    }
    html.push_str("</p></div><div class=\"head-actions\"><a class=\"import-btn\" href=\"");
    html.push_str(IMPORT_URL);
    html.push_str(&format!(
        "\" title=\"{}\">{}</a><div class=\"search\">",
        escape_html(tr("bookmarks.import_title")),
        escape_html(tr("bookmarks.import_html_btn"))
    ));
    html.push_str(crate::page_theme::search_icon());
    html.push_str(&format!(
        "<input id=\"q\" type=\"search\" autofocus autocomplete=\"off\" aria-label=\"{}\" placeholder=\"{}\"></div></div></header>",
        escape_html(tr("bookmarks.search_aria")),
        escape_html(tr("bookmarks.search_placeholder"))
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }
    html.push_str(&format!(
        "<p class=\"hint\"><span class=\"chip\">★ Ctrl+D</span> {}</p>",
        escape_html(tr("bookmarks.hint"))
    ));
    html.push_str("<section class=\"card\"><ul id=\"list\" style=\"list-style:none;margin:0;padding:0\">");
    for bookmark in bookmarks {
        let url = escape_html(&bookmark.url);
        let raw_title = if bookmark.title.trim().is_empty() {
            host_of(&bookmark.url)
        } else {
            bookmark.title.trim().to_string()
        };
        let badge = escape_html(&initial_of(&raw_title));
        let title_escaped = escape_html(&raw_title);
        let search = escape_html(&format!("{raw_title} {}", bookmark.url).to_lowercase());
        html.push_str(&format!(
            "<li class=\"entry\" data-search=\"{search}\"><span class=\"badge\" aria-hidden=\"true\">{badge}</span><a href=\"{url}\" title=\"{url}\"><span class=\"title\">{title_escaped}</span><span class=\"url\">{url}</span></a></li>"
        ));
    }
    html.push_str("</ul><div id=\"empty\" class=\"empty\"");
    if !bookmarks.is_empty() {
        html.push_str(" hidden");
    }
    html.push_str("><span class=\"empty-icon\"><svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linejoin=\"round\"><path d=\"m12 3.5 2.6 5.4 5.9.8-4.3 4.2 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.7l5.9-.8L12 3.5z\"/></svg></span><span id=\"empty-msg\">");
    html.push_str(if bookmarks.is_empty() {
        tr("bookmarks.empty_none")
    } else {
        tr("bookmarks.empty_no_results")
    });
    html.push_str("</span></div></section></main>");
    html.push_str(&crate::i18n::js_bundle(lang, BOOKMARKS_JS_KEYS));
    html.push_str("<script>");
    html.push_str(
        r#"
const T = window.__JUPITER_I18N || {};
function tx(k, fb) { return T[k] || fb; }
const input = document.getElementById('q');
const items = Array.from(document.querySelectorAll('.entry'));
const empty = document.getElementById('empty');
const emptyMsg = document.getElementById('empty-msg');
function filter() {
  const q = input.value.trim().toLowerCase();
  let shown = 0;
  for (const el of items) {
    const ok = !q || (el.dataset.search || '').includes(q);
    el.hidden = !ok;
    if (ok) shown++;
  }
  empty.hidden = shown > 0;
  emptyMsg.textContent = items.length ? tx('bookmarks.empty_no_results', 'Sin resultados.') : tx('bookmarks.empty_none', 'Aún no tienes marcadores. Pulsa la estrella o Ctrl+D en una página.');
}
input.addEventListener('input', filter);
filter();
"#,
    );
    html.push_str("</script></body></html>");
    html
}

const BOOKMARKS_JS_KEYS: &[&str] = &["bookmarks.empty_no_results", "bookmarks.empty_none"];

/// URL `data:` de la página interna de marcadores con el tema e marca indicados.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(&all(), cfg, brand_tag))
}

/// URL `data:` de marcadores con un aviso (resultado de importar).
pub fn page_url_with_notice(notice: &str, cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page_with_notice(
        &all(),
        cfg,
        brand_tag,
        Some(notice),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Bookmark> {
        vec![
            Bookmark {
                url: "https://example.com/".to_string(),
                title: "Ejemplo & Cía".to_string(),
                added_at: 1_700_000_000,
            },
            Bookmark {
                url: "https://example.org/ruta".to_string(),
                title: String::new(),
                added_at: 1_700_000_100,
            },
        ]
    }

    #[test]
    fn bookmarks_roundtrip() {
        let original = sample();
        assert_eq!(parse_bookmarks(&format_bookmarks(&original)), original);
    }

    #[test]
    fn invalid_and_duplicate_bookmarks_are_discarded() {
        let text = "1\thttps://example.com/\tUno\n2\thttps://example.com/\tDuplicado\n3\tjavascript:alert(1)\tMal\n4\thttps://example.org/\tDos\n";
        let parsed = parse_bookmarks(text);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].title, "Uno");
        assert_eq!(parsed[1].url, "https://example.org/");
    }

    fn render(bookmarks: &[Bookmark]) -> String {
        render_page(bookmarks, &Config::default(), "Rust · CEF")
    }

    #[test]
    fn render_escapes_and_uses_host_when_title_missing() {
        let html = render(&sample());
        assert!(html.contains("Ejemplo &amp; Cía"));
        assert!(html.contains(">example.org<"));
        assert!(html.contains("href=\"https://example.com/\""));
        assert!(!html.contains("<script>alert"));
    }

    #[test]
    fn render_empty_state() {
        let html = render(&[]);
        assert!(html.contains("Aún no tienes marcadores"));
        assert!(!html.contains("class=\"entry\""));
    }

    #[test]
    fn render_uses_config_theme_and_brand_tag() {
        let cfg = Config {
            accent: "blue".to_string(),
            page_theme: "sunset".to_string(),
            ..Config::default()
        };
        let html = render_page(&[], &cfg, "Servo");
        assert!(html.contains("--accent:#3f8cff"));
        assert!(html.contains("--bg:#17100e"));
        assert!(html.contains("<span class=\"tag\">Servo</span>"));
        assert!(!html.contains("Rust · CEF"));
    }

    #[test]
    fn clean_field_removes_control_separators() {
        let bookmark = Bookmark {
            url: "https://example.com/".to_string(),
            title: "Hola\ntab\taquí".to_string(),
            added_at: 1,
        };
        let text = format_bookmarks(&[bookmark]);
        assert_eq!(text.matches('\t').count(), 2);
        assert_eq!(parse_bookmarks(&text)[0].title, "Hola tab aquí");
    }

    #[test]
    fn netscape_html_parse_handles_chrome_edge_firefox_exports() {
        let html = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Bookmarks</TITLE>
<H1>Bookmarks</H1>
<DL><p>
    <DT><H3 ADD_DATE="1700000000">Barra de marcadores</H3>
    <DL><p>
        <DT><A HREF="https://www.youtube.com/" ADD_DATE="1700000000" ICON="data:image/png;base64,AAAA">YouTube</A>
        <DT><A HREF='https://example.org/a?x=1&amp;y=2' add_date="1">Ejemplo &amp; C&iacute;a &lt;3</A>
        <DT><A HREF=https://sin-comillas.example/ruta>Sin comillas</A>
        <DT><A HREF="javascript:alert(1)">Malicioso</A>
        <DT><A HREF="https://www.youtube.com/">Duplicado</A>
        <DT><a href="https://docs.rs/serde">Serde <b>docs</b></a>
    </DL><p>
    <DT><A HREF="http://plano.example/">Plano &#38; &#x1F600;</A>
</DL><p>"#;
        let parsed = parse_netscape_html(html);
        assert_eq!(parsed.len(), 5, "{parsed:?}");
        assert_eq!(
            parsed[0],
            ("https://www.youtube.com/".to_string(), "YouTube".to_string())
        );
        assert_eq!(parsed[1].0, "https://example.org/a?x=1&y=2");
        assert_eq!(parsed[1].1, "Ejemplo & Cía <3");
        assert_eq!(parsed[2].0, "https://sin-comillas.example/ruta");
        assert_eq!(parsed[2].1, "Sin comillas");
        assert_eq!(parsed[3].0, "https://docs.rs/serde");
        assert_eq!(parsed[3].1, "Serde docs");
        assert_eq!(parsed[4].0, "http://plano.example/");
        assert_eq!(parsed[4].1, "Plano & 😀");
        assert!(parse_netscape_html("<html>hola & “comillas” <a>sin href</a></html>").is_empty());
        assert!(parse_netscape_html("").is_empty());
    }

    #[test]
    fn merge_imported_skips_duplicates_invalid_and_respects_cap() {
        let mut existing = vec![Bookmark {
            url: "https://example.com/".to_string(),
            title: "Existente".to_string(),
            added_at: 10,
        }];
        let incoming = vec![
            ("https://example.com/".to_string(), "Dup".to_string()),
            ("https://nuevo.example/".to_string(), "Nuevo\ntab\ttítulo".to_string()),
            ("ftp://no-valido.example/".to_string(), "FTP".to_string()),
            ("https://otro.example/".to_string(), "Otro".to_string()),
        ];
        let (added, skipped) = merge_imported(&mut existing, &incoming, 1000);
        assert_eq!((added, skipped), (2, 2));
        assert_eq!(existing.len(), 3);
        assert_eq!(existing[1].title, "Nuevo tab título");
        assert_eq!(existing[1].added_at, 1001);
        assert_eq!(existing[2].added_at, 1003);

        let mut full: Vec<Bookmark> = (0..MAX_BOOKMARKS)
            .map(|i| Bookmark {
                url: format!("https://lleno.example/{i}"),
                title: String::new(),
                added_at: 1,
            })
            .collect();
        let (added, skipped) = merge_imported(
            &mut full,
            &[("https://sobra.example/".to_string(), "Sobra".to_string())],
            5,
        );
        assert_eq!((added, skipped), (0, 1));
        assert_eq!(full.len(), MAX_BOOKMARKS);
    }

    #[test]
    fn import_action_accepts_internal_url_only() {
        assert!(is_import_action(IMPORT_URL));
        assert!(is_import_action("https://jupiter.invalid/bookmarks/import?x=1"));
        assert!(!is_import_action("https://jupiter.invalid/bookmarks/importar"));
        assert!(!is_import_action("https://example.com/bookmarks/import"));
    }

    #[test]
    fn render_has_import_button_and_escaped_notice() {
        let html = render_page_with_notice(&[], &Config::default(), "CEF", Some("Importados <3> & 1"));
        assert!(html.contains(&format!("href=\"{IMPORT_URL}\"")));
        assert!(html.contains(">Importar HTML</a>"));
        assert!(html.contains("class=\"notice\" role=\"status\">Importados &lt;3&gt; &amp; 1</p>"));
        assert!(html.contains("Chrome, Edge o Firefox"));
        let plain = render(&[]);
        assert!(plain.contains("Importar HTML"));
        assert!(!plain.contains("class=\"notice\""));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let html = render_page(&sample(), &cfg, "CEF");
        assert!(html.contains("<title>Bookmarks</title>"));
        assert!(html.contains("Import HTML"));
        assert!(html.contains("Chrome, Edge or Firefox"));
        assert!(html.contains("\"bookmarks.empty_none\":"));
        let ru_cfg = Config {
            language: "ru".to_string(),
            ..Config::default()
        };
        let ru = render_page(&[], &ru_cfg, "CEF");
        assert!(ru.contains("<title>Закладки</title>"));
        assert!(ru.contains("Импорт HTML"));
        assert!(ru.contains("Закладок пока нет."));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in BOOKMARKS_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }
}
