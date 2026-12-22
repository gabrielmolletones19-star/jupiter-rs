//! Paleta de comandos (`Ctrl+K`): página interna HTML autocontenida, sin servidor ni IPC.
//!
//! Lista pestañas abiertas, acciones del navegador, marcadores e historial reciente; filtra
//! en vivo en JS, se maneja con ↑/↓/Enter/Esc y ejecuta al hacer clic. Las acciones internas
//! (`https://jupiter.invalid/palette?...`) se interceptan en `RequestHandler::on_before_browse`;
//! las URLs normales navegan en esta misma pestaña (que pasa a ser la página elegida).

use crate::bookmarks::Bookmark;
use crate::config::Config;
use crate::history::HistoryEntry;

/// Título de la página (también sirve para detectar una paleta ya abierta).
pub const TITLE: &str = "Paleta";
/// Prefijo de las URLs de acción (`jupiter.invalid`: nunca sale a la red).
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/palette";

const MAX_BOOKMARKS: usize = 40;
const MAX_HISTORY: usize = 40;

/// Acción de la paleta que ejecuta Rust (parseada de `jupiter.invalid/palette?...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ActivateTab(u32),
    CloseTab,
    NewTab,
    PrivateTab,
    History,
    Bookmarks,
    Settings,
    Shields,
    Games,
    Downloads,
    Updates,
    Passwords,
    Profiles,
    Privacy,
    MoveTabLeft,
    MoveTabRight,
    ToggleBookmarksBar,
    Go(String),
}

/// Datos mínimos de una pestaña para pintarla en la lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub id: u32,
    pub title: String,
    pub url: String,
    pub active: bool,
    pub sleeping: bool,
}

/// Traduce una URL de acción de la paleta. `None` si la URL no es nuestra o está mal formada.
pub fn parse_action(url: &str) -> Option<Action> {
    let query = url.strip_prefix(ACTION_PREFIX)?.strip_prefix('?')?;
    let pairs = parse_query(query);
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    match get("action")? {
        "activate" => get("tab")?.parse::<u32>().ok().map(Action::ActivateTab),
        "close" => Some(Action::CloseTab),
        "newtab" => Some(Action::NewTab),
        "private" => Some(Action::PrivateTab),
        "history" => Some(Action::History),
        "bookmarks" => Some(Action::Bookmarks),
        "settings" => Some(Action::Settings),
        "shields" => Some(Action::Shields),
        "games" => Some(Action::Games),
        "downloads" => Some(Action::Downloads),
        "updates" => Some(Action::Updates),
        "passwords" => Some(Action::Passwords),
        "profiles" => Some(Action::Profiles),
        "privacy" => Some(Action::Privacy),
        "move-tab-left" => Some(Action::MoveTabLeft),
        "move-tab-right" => Some(Action::MoveTabRight),
        "bookmarks-bar" => Some(Action::ToggleBookmarksBar),
        "go" => {
            let q = get("q").unwrap_or("").trim();
            if q.is_empty() {
                None
            } else {
                Some(Action::Go(q.to_string()))
            }
        }
        _ => None,
    }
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

fn engine_name(engine: &str) -> &'static str {
    match engine {
        "duckduckgo" => "DuckDuckGo",
        "bing" => "Bing",
        _ => "Google",
    }
}

/// URL `data:` de la paleta con las pestañas, marcadores e historial compartidos.
pub fn page_url(tabs: &[TabItem], search_engine: &str, cfg: &Config) -> String {
    let bookmarks: Vec<Bookmark> = crate::bookmarks::all()
        .into_iter()
        .rev()
        .take(MAX_BOOKMARKS)
        .collect();
    let mut seen = std::collections::HashSet::new();
    let history: Vec<HistoryEntry> = crate::history::recent()
        .into_iter()
        .filter(|e| seen.insert(e.url.clone()))
        .take(MAX_HISTORY)
        .collect();
    crate::html::data_url(&render_page(
        tabs,
        &bookmarks,
        &history,
        engine_name(search_engine),
        cfg,
    ))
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

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut t: String = text.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    rest.split(['/', '?', '#'])
        .next()
        .unwrap_or(rest)
        .trim_start_matches("www.")
        .to_string()
}

fn display_title(title: &str, url: &str, lang: crate::i18n::Lang) -> String {
    let t = title.trim();
    if !t.is_empty() && t != "about:blank" {
        return truncate(t, 80);
    }
    let host = host_of(url);
    if host.is_empty() {
        crate::i18n::t(lang, "nav.tab_new").to_string()
    } else {
        truncate(&host, 80)
    }
}

fn initial_of(text: &str) -> String {
    text.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "J".to_string())
}

const IC_PLUS: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>"#;
const IC_CLOCK: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>"#;
const IC_STAR: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><path d="m12 3.6 2.6 5.3 5.8.8-4.2 4.1 1 5.8-5.2-2.7-5.2 2.7 1-5.8L3.6 9.7l5.8-.8L12 3.6z"/></svg>"#;
const IC_SHIELD: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"><path d="M12 3 20 6v6c0 5-3.3 8.2-8 10-4.7-1.8-8-5-8-10V6l8-3z"/><path d="m9 12 2 2 4-4"/></svg>"#;
const IC_GAME: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 8h9a4.5 4.5 0 0 1 4.4 5.5l-.7 3.2a2.3 2.3 0 0 1-4 1l-1.5-1.7H9.3l-1.5 1.7a2.3 2.3 0 0 1-4-1l-.7-3.2A4.5 4.5 0 0 1 7.5 8z"/><path d="M7.5 11v3M6 12.5h3"/><circle cx="15.7" cy="11.6" r=".8" fill="currentColor" stroke="none"/><circle cx="17.8" cy="13.6" r=".8" fill="currentColor" stroke="none"/></svg>"#;
const IC_DOWNLOAD: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v10.5"/><path d="m7.5 10.5 4.5 4.5 4.5-4.5"/><path d="M4.5 19.5h15"/></svg>"#;
const IC_UPDATE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.4-5.7"/><path d="M20 4.5v4.2h-4.2"/></svg>"#;
const IC_KEY: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="15.5" r="3.5"/><path d="M10.6 13 19 4.6M16 7.6l2.6 2.6M13.6 10l1.8 1.8"/></svg>"#;
const IC_USERS: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="8.2" r="3.2"/><path d="M3.2 19c.6-3.1 2.9-4.8 5.8-4.8s5.2 1.7 5.8 4.8"/><path d="M15.4 5.4a3 3 0 0 1 0 5.6M17.4 14.5c2 .5 3.2 1.9 3.6 4.5"/></svg>"#;
const IC_TRASH: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 7h15M9.5 7V4.8h5V7M6.8 7l.9 12.2h8.6L17.2 7M10 10.5v5.5M14 10.5v5.5"/></svg>"#;
const IC_PRIVATE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.6"/><path d="M12 3.4a8.6 8.6 0 0 1 0 17.2Z" fill="currentColor" stroke="none"/></svg>"#;
const IC_ARROW_LEFT: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M19 12H5M11 6l-6 6 6 6"/></svg>"#;
const IC_ARROW_RIGHT: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6"/></svg>"#;
const IC_GEAR: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3.2"/><path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M18.5 5.5l-1.7 1.7M7.2 16.8l-1.7 1.7"/></svg>"#;
const IC_BAR: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="M3 9.5h18M7.5 14.5h5"/></svg>"#;
const IC_CLOSE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m6 6 12 12M18 6 6 18"/></svg>"#;
const IC_SEARCH: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="6.5"/><path d="m20 20-3.6-3.6"/></svg>"#;

/// Comandos fijos: clave de etiqueta, clave de descripción, query de acción, atajo, icono
/// y palabras clave de búsqueda (las etiquetas/descripciones salen del catálogo i18n).
const ACTIONS: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "palette.action.newtab.label",
        "palette.action.newtab.desc",
        "newtab",
        "Ctrl+T",
        IC_PLUS,
        "nueva tab pestana abrir new tab open",
    ),
    (
        "palette.action.private.label",
        "palette.action.private.desc",
        "private",
        "Ctrl+Mayús+N",
        IC_PRIVATE,
        "incognito privado privada nueva pestana privacidad private incognito",
    ),
    (
        "palette.action.history.label",
        "palette.action.history.desc",
        "history",
        "Ctrl+H",
        IC_CLOCK,
        "historial visitas recientes history visits",
    ),
    (
        "palette.action.bookmarks.label",
        "palette.action.bookmarks.desc",
        "bookmarks",
        "Ctrl+Mayús+O",
        IC_STAR,
        "marcadores favoritos bookmarks",
    ),
    (
        "palette.action.shields.label",
        "palette.action.shields.desc",
        "shields",
        "",
        IC_SHIELD,
        "escudos adblock bloqueo privacidad cookies shields blocking",
    ),
    (
        "palette.action.settings.label",
        "palette.action.settings.desc",
        "settings",
        "Ctrl+,",
        IC_GEAR,
        "ajustes configuracion preferencias settings",
    ),
    (
        "palette.action.games.label",
        "palette.action.games.desc",
        "games",
        "",
        IC_GAME,
        "juegos games 2048 serpiente snake doom arcade offline",
    ),
    (
        "palette.action.downloads.label",
        "palette.action.downloads.desc",
        "downloads",
        "",
        IC_DOWNLOAD,
        "descargas downloads archivos ficheros files",
    ),
    (
        "palette.action.updates.label",
        "palette.action.updates.desc",
        "updates",
        "",
        IC_UPDATE,
        "actualizaciones actualizar update version releases github",
    ),
    (
        "palette.action.passwords.label",
        "palette.action.passwords.desc",
        "passwords",
        "",
        IC_KEY,
        "contrasenas contrasena password boveda vault csv importar seguridad passwords",
    ),
    (
        "palette.action.profiles.label",
        "palette.action.profiles.desc",
        "profiles",
        "",
        IC_USERS,
        "perfiles profile cuentas usuario datos cambiar profiles",
    ),
    (
        "palette.action.privacy.label",
        "palette.action.privacy.desc",
        "privacy",
        "",
        IC_TRASH,
        "privacidad borrar datos limpiar historial cookies cache descargas privacy clear",
    ),
    (
        "palette.action.move_left.label",
        "palette.action.move_left.desc",
        "move-tab-left",
        "Ctrl+Mayús+Pág.Arriba",
        IC_ARROW_LEFT,
        "mover pestana izquierda reordenar tabs move tab left",
    ),
    (
        "palette.action.move_right.label",
        "palette.action.move_right.desc",
        "move-tab-right",
        "Ctrl+Mayús+Pág.Abajo",
        IC_ARROW_RIGHT,
        "mover pestana derecha reordenar tabs move tab right",
    ),
    (
        "palette.action.bookmarks_bar.label",
        "palette.action.bookmarks_bar.desc",
        "bookmarks-bar",
        "Ctrl+Mayús+B",
        IC_BAR,
        "barra marcadores mostrar ocultar bookmarks bar",
    ),
    (
        "palette.action.close.label",
        "palette.action.close.desc",
        "close",
        "Esc",
        IC_CLOSE,
        "cerrar paleta salir volver close palette",
    ),
];

const PAGE_STYLE: &str = r#"
body{min-height:100vh;display:flex;justify-content:center;align-items:flex-start;padding:clamp(34px,10vh,104px) 20px 44px;overflow-y:auto}
.pal-wrap{width:min(780px,100%)}
.pal-brand{display:flex;align-items:center;gap:10px;margin-bottom:14px;font-weight:700;letter-spacing:-.01em}
.pal-brand .orb{width:24px;height:24px}
.pal-brand .tag{font-size:10px;letter-spacing:.10em;text-transform:uppercase;color:var(--accent-text);background:rgba(var(--accent-rgb),.12);border:1px solid rgba(var(--accent-rgb),.30);padding:4px 9px;border-radius:999px;font-weight:650}
.pal-box{border:1px solid var(--border-strong);border-radius:20px;background:linear-gradient(180deg,rgba(25,29,40,.96),rgba(15,17,24,.97));box-shadow:0 28px 80px rgba(0,0,0,.55),0 0 0 1px rgba(var(--accent-rgb),.08);overflow:hidden}
.pal-search{display:flex;align-items:center;gap:12px;padding:13px 18px;border-bottom:1px solid var(--border);background:rgba(255,255,255,.02)}
.pal-search svg{width:20px;height:20px;color:var(--accent-text);flex:0 0 auto}
.pal-search input{flex:1;min-width:0;border:0;background:transparent;outline:none;color:var(--text-strong);font-size:17px;font-weight:550;letter-spacing:-.01em;padding:6px 0}
.pal-search input::placeholder{color:var(--faint);font-weight:450}
.pal-results{padding:8px;max-height:min(56vh,520px);overflow-y:auto;overscroll-behavior:contain}
.group+.group{margin-top:6px}
.group-head{padding:8px 10px 4px;font-size:10.5px;font-weight:700;letter-spacing:.12em;text-transform:uppercase;color:var(--accent-text)}
.item{display:flex;align-items:center;gap:12px;padding:9px 11px;border-radius:12px;border:1px solid transparent;text-decoration:none;color:var(--text);transition:background .1s,border-color .1s}
.item:hover,.item.on{background:rgba(var(--accent-rgb),.14);border-color:rgba(var(--accent-rgb),.36)}
.item.on .t{color:#fff}
.ic{width:32px;height:32px;border-radius:10px;display:grid;place-items:center;flex:0 0 auto;font-weight:750;font-size:13px;background:rgba(255,255,255,.055);border:1px solid var(--border);color:var(--accent-text)}
.ic svg{width:16px;height:16px}
.ic.tab{background:linear-gradient(135deg,rgba(var(--accent-text-rgb),.22),rgba(var(--accent-2-rgb),.14));color:var(--accent-text);font-size:14px}
.ic.act{background:var(--accent-soft);border-color:rgba(var(--accent-rgb),.28);color:var(--accent-text)}
.ic.star{background:rgba(255,210,138,.10);border-color:rgba(255,210,138,.24);color:var(--warning)}
.ic.clock{background:rgba(var(--accent-2-rgb),.10);border-color:rgba(var(--accent-2-rgb),.23);color:var(--accent-2)}
.main{min-width:0;flex:1;display:flex;flex-direction:column;gap:2px}
.t{font-size:13.8px;font-weight:650;color:var(--text-strong);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.s{font-size:12px;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pill{flex-shrink:0;font-size:10.5px;font-weight:650;padding:3px 8px;border-radius:999px;border:1px solid var(--border);background:rgba(255,255,255,.045);color:#c9cfdd;white-space:nowrap}
kbd{display:inline-flex;align-items:center;padding:2px 7px;border-radius:6px;border:1px solid rgba(255,255,255,.12);background:rgba(255,255,255,.055);color:#c9cfdd;font-family:inherit;font-size:10.5px;font-weight:650;white-space:nowrap}
.no-results{padding:26px 16px;text-align:center;color:var(--muted);font-size:13px}
.go{border-top:1px dashed var(--border);margin-top:6px;border-radius:0 0 12px 12px}
.pal-foot{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:10px 16px;border-top:1px solid var(--border);color:var(--faint);font-size:11.5px;background:rgba(0,0,0,.14)}
.hints{display:inline-flex;align-items:center;gap:5px;flex-wrap:wrap}
@media(max-width:600px){.pal-foot{justify-content:center}.hints{display:none}}
"#;

const SCRIPT: &str = r#"
const T = window.__JUPITER_I18N || {};
function tx(k, fb) { const v = T['palette.' + k]; return (v === undefined || v === null || v === '') ? fb : v; }
const input = document.getElementById('q');
const engine = document.body.dataset.engine || 'Google';
const staticRows = Array.from(document.querySelectorAll('#results a.item[data-search]'));
const goRow = document.getElementById('go-row');
const goLabel = document.getElementById('go-label');
const goSub = document.getElementById('go-sub');
const groups = Array.from(document.querySelectorAll('.group'));
const countEl = document.getElementById('count');
const emptyEl = document.getElementById('no-results');
let sel = -1;

function norm(s) {
  return (s || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
}
function looksLikeUrl(q) {
  if (/^https?:\/\//i.test(q)) return true;
  if (/\s/.test(q)) return false;
  return /^[\w-]+(\.[\w-]+)+(:\d+)?(\/.*)?$/.test(q) || /^(localhost|127\.0\.0\.1)(:\d+)?(\/.*)?$/i.test(q);
}
function updateGo() {
  const q = input.value.trim();
  if (!q) { goRow.hidden = true; return; }
  const isUrl = looksLikeUrl(q);
  goLabel.textContent = isUrl ? (tx('js.open', 'Abrir') + ' ' + q) : (tx('js.search_prefix', 'Buscar \u00ab') + q + tx('js.search_mid', '\u00bb en') + ' ' + engine);
  goSub.textContent = isUrl ? tx('js.go_direct', 'Ir directamente a la direcci\u00f3n') : tx('js.go_search', 'Usar el buscador configurado');
  goRow.href = goRow.dataset.base + '?action=go&q=' + encodeURIComponent(q);
  goRow.hidden = false;
}
function visible() {
  const vis = staticRows.filter((r) => !r.hidden);
  if (goRow && !goRow.hidden) vis.push(goRow);
  return vis;
}
function setSel(i) {
  const vis = visible();
  if (!vis.length) {
    sel = -1;
    staticRows.forEach((r) => r.classList.remove('on'));
    if (goRow) goRow.classList.remove('on');
    return;
  }
  sel = ((i % vis.length) + vis.length) % vis.length;
  const current = vis[sel];
  for (const r of staticRows) r.classList.toggle('on', r === current);
  if (goRow) goRow.classList.toggle('on', goRow === current);
  if (current.scrollIntoView) current.scrollIntoView({ block: 'nearest' });
}
function filter() {
  const tokens = norm(input.value.trim()).split(/\s+/).filter(Boolean);
  for (const r of staticRows) {
    const hay = norm(r.dataset.search || '');
    r.hidden = !tokens.every((t) => hay.includes(t));
  }
  updateGo();
  for (const g of groups) {
    const any = Array.from(g.querySelectorAll('a.item')).some((r) => !r.hidden);
    g.hidden = !any;
  }
  const vis = visible();
  countEl.textContent = tx('js.result_count', '{0} resultado(s)').replace('{0}', String(vis.length));
  emptyEl.hidden = vis.length > 0;
  setSel(0);
}
function activate() {
  const vis = visible();
  const cur = vis[sel] || vis[0];
  if (!cur) return;
  if (cur.id === 'go-row') updateGo();
  cur.click();
}
input.addEventListener('input', filter);
for (const r of staticRows) r.addEventListener('mouseenter', () => setSel(visible().indexOf(r)));
if (goRow) goRow.addEventListener('mouseenter', () => setSel(visible().indexOf(goRow)));
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    e.preventDefault();
    location.href = goRow.dataset.base + '?action=close';
    return;
  }
  if (e.key === 'ArrowDown') { e.preventDefault(); setSel(sel + 1); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); setSel(sel - 1); }
  else if (e.key === 'Enter') { e.preventDefault(); activate(); }
});
filter();
input.focus();
"#;

fn item_html(
    kind: &str,
    icon_inner: &str,
    href: &str,
    title: &str,
    sub: &str,
    search: &str,
    meta: &str,
) -> String {
    format!(
        "<a class=\"item\" href=\"{}\" data-search=\"{}\"><span class=\"ic {}\">{}</span><span class=\"main\"><span class=\"t\">{}</span><span class=\"s\">{}</span></span>{}</a>",
        escape_html(href),
        escape_html(search),
        escape_html(kind),
        icon_inner,
        escape_html(title),
        escape_html(sub),
        meta
    )
}

/// Genera el HTML de la paleta (función pura para pruebas).
pub fn render_page(
    tabs: &[TabItem],
    bookmarks: &[Bookmark],
    history: &[HistoryEntry],
    search_name: &str,
    cfg: &Config,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let mut html = String::with_capacity(8192 + tabs.len() * 320);
    html.push_str(&crate::page_theme::page_start_config(
        tr("palette.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str(&format!(
        "<body data-engine=\"{}\"><main class=\"pal-wrap\">",
        escape_html(search_name)
    ));
    html.push_str(&format!(
        "<header class=\"pal-brand\"><span class=\"orb\"></span><strong>Jupiter</strong><span class=\"tag\">{}</span></header>",
        escape_html(tr("palette.tag"))
    ));
    html.push_str("<section class=\"pal-box\"><div class=\"pal-search\">");
    html.push_str(crate::page_theme::search_icon());
    html.push_str(&format!(
        "<input id=\"q\" type=\"text\" autocomplete=\"off\" spellcheck=\"false\" autofocus aria-label=\"{}\" placeholder=\"{}\"></div>",
        escape_html(tr("palette.search_aria")),
        escape_html(tr("palette.search_placeholder"))
    ));
    html.push_str("<div id=\"results\" class=\"pal-results\">");

    if !tabs.is_empty() {
        html.push_str(&format!(
            "<div class=\"group\"><div class=\"group-head\">{}</div>",
            escape_html(tr("palette.tabs_group"))
        ));
        for tab in tabs {
            let title = display_title(&tab.title, &tab.url, lang);
            let sub = if tab.url.is_empty() {
                tr("palette.internal_page").to_string()
            } else {
                tab.url.clone()
            };
            let href = format!("{ACTION_PREFIX}?action=activate&tab={}", tab.id);
            let mut meta = String::new();
            if tab.active {
                meta.push_str(&format!(
                    "<span class=\"pill\">{}</span>",
                    escape_html(tr("palette.active"))
                ));
            } else if tab.sleeping {
                meta.push_str(&format!(
                    "<span class=\"pill\">◌ {}</span>",
                    escape_html(tr("palette.sleeping"))
                ));
            }
            let search = format!("{} {} pestaña pestana tab", title, tab.url).to_lowercase();
            let icon = escape_html(&initial_of(&title));
            html.push_str(&item_html("tab", &icon, &href, &title, &sub, &search, &meta));
        }
        html.push_str("</div>");
    }

    html.push_str(&format!(
        "<div class=\"group\"><div class=\"group-head\">{}</div>",
        escape_html(tr("palette.actions_group"))
    ));
    for (label_key, desc_key, query, shortcut, icon, keywords) in ACTIONS {
        let label = crate::i18n::t(lang, label_key);
        let desc = crate::i18n::t(lang, desc_key);
        let href = format!("{ACTION_PREFIX}?action={query}");
        let meta = if shortcut.is_empty() {
            String::new()
        } else {
            format!("<kbd>{}</kbd>", escape_html(shortcut))
        };
        let search = format!("{label} {desc} {keywords} {query}").to_lowercase();
        html.push_str(&item_html("act", icon, &href, label, desc, &search, &meta));
    }
    html.push_str("</div>");

    if !bookmarks.is_empty() {
        html.push_str(&format!(
            "<div class=\"group\"><div class=\"group-head\">{}</div>",
            escape_html(tr("palette.bookmarks_group"))
        ));
        for bookmark in bookmarks {
            let title = display_title(&bookmark.title, &bookmark.url, lang);
            let search = format!("{} {} marcador bookmark", title, bookmark.url).to_lowercase();
            html.push_str(&item_html(
                "star",
                IC_STAR,
                &bookmark.url,
                &title,
                &bookmark.url,
                &search,
                "",
            ));
        }
        html.push_str("</div>");
    }

    if !history.is_empty() {
        html.push_str(&format!(
            "<div class=\"group\"><div class=\"group-head\">{}</div>",
            escape_html(tr("palette.history_group"))
        ));
        for entry in history {
            let title = display_title(&entry.title, &entry.url, lang);
            let search = format!("{} {} historial history", title, entry.url).to_lowercase();
            html.push_str(&item_html(
                "clock",
                IC_CLOCK,
                &entry.url,
                &title,
                &entry.url,
                &search,
                "",
            ));
        }
        html.push_str("</div>");
    }

    html.push_str(&format!(
        "<div id=\"no-results\" class=\"no-results\" hidden>{}</div>",
        escape_html(tr("palette.no_results"))
    ));
    html.push_str(&format!(
        "<a class=\"item go\" id=\"go-row\" href=\"#\" data-base=\"{}\" hidden><span class=\"ic act\">{}</span><span class=\"main\"><span class=\"t\" id=\"go-label\"></span><span class=\"s\" id=\"go-sub\"></span></span><kbd>Enter</kbd></a>",
        escape_html(ACTION_PREFIX),
        IC_SEARCH
    ));
    html.push_str("</div>");
    html.push_str(&format!(
        "<div class=\"pal-foot\"><span class=\"hints\"><kbd>↑</kbd> <kbd>↓</kbd> {} <span>·</span> <kbd>Enter</kbd> {} <span>·</span> <kbd>Esc</kbd> {}</span><span id=\"count\"></span></div>",
        escape_html(tr("palette.move")),
        escape_html(tr("palette.open")),
        escape_html(tr("palette.close"))
    ));
    html.push_str("</section></main>");
    html.push_str(&crate::i18n::js_bundle(lang, PALETTE_JS_KEYS));
    html.push_str("<script>");
    html.push_str(SCRIPT);
    html.push_str("</script></body></html>");
    html
}

/// Claves de catálogo que usa el JavaScript de la paleta (fila «ir/buscar» y contador).
const PALETTE_JS_KEYS: &[&str] = &[
    "palette.js.open",
    "palette.js.search_prefix",
    "palette.js.search_mid",
    "palette.js.go_direct",
    "palette.js.go_search",
    "palette.js.result_count",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tabs() -> Vec<TabItem> {
        vec![
            TabItem {
                id: 1,
                title: "Ejemplo & Cía".to_string(),
                url: "https://example.com/a?x=1&y=2".to_string(),
                active: true,
                sleeping: false,
            },
            TabItem {
                id: 7,
                title: String::new(),
                url: "https://docs.example.org/".to_string(),
                active: false,
                sleeping: true,
            },
        ]
    }

    fn sample_marks() -> Vec<Bookmark> {
        vec![Bookmark {
            url: "https://rust-lang.org/".to_string(),
            title: "Rust <b>".to_string(),
            added_at: 1,
        }]
    }

    fn sample_history() -> Vec<HistoryEntry> {
        vec![HistoryEntry {
            url: "https://news.example.net/".to_string(),
            title: "Noticias".to_string(),
            visited_at: 1,
        }]
    }

    #[test]
    fn parse_action_covers_all() {
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=activate&tab=7"),
            Some(Action::ActivateTab(7))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=close"),
            Some(Action::CloseTab)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=newtab"),
            Some(Action::NewTab)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=private"),
            Some(Action::PrivateTab)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=history"),
            Some(Action::History)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=bookmarks"),
            Some(Action::Bookmarks)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=settings"),
            Some(Action::Settings)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=shields"),
            Some(Action::Shields)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=games"),
            Some(Action::Games)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=downloads"),
            Some(Action::Downloads)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=updates"),
            Some(Action::Updates)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=passwords"),
            Some(Action::Passwords)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=profiles"),
            Some(Action::Profiles)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=privacy"),
            Some(Action::Privacy)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=move-tab-left"),
            Some(Action::MoveTabLeft)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=move-tab-right"),
            Some(Action::MoveTabRight)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=bookmarks-bar"),
            Some(Action::ToggleBookmarksBar)
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=go&q=gato+bonito%20%F0%9F%90%88"),
            Some(Action::Go("gato bonito 🐈".to_string()))
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=go&q=%20%20"),
            None
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=activate&tab=x"),
            None
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette?action=nope"),
            None
        );
        assert_eq!(
            parse_action("https://jupiter.invalid/palette"),
            None
        );
        assert_eq!(parse_action("https://example.com/palette?action=close"), None);
    }

    #[test]
    fn render_lists_sections_actions_links_and_escapes() {
        let html = render_page(
            &sample_tabs(),
            &sample_marks(),
            &sample_history(),
            "DuckDuckGo",
            &Config::default(),
        );
        assert!(html.contains("<title>Paleta</title>"));
        assert!(html.contains("data-engine=\"DuckDuckGo\""));
        assert!(html.contains("Pestañas abiertas"));
        assert!(html.contains("Acciones"));
        assert!(html.contains(">Marcadores</div>"));
        assert!(html.contains("Historial reciente"));
        assert!(html.contains("href=\"https://jupiter.invalid/palette?action=activate&amp;tab=1\""));
        assert!(html.contains("href=\"https://jupiter.invalid/palette?action=activate&amp;tab=7\""));
        assert!(html.contains("action=history"));
        assert!(html.contains("action=bookmarks-bar"));
        assert!(html.contains("Dormida"));
        assert!(html.contains("action=settings"));
        assert!(html.contains("action=games"));
        assert!(html.contains(">Juegos</span>"));
        assert!(html.contains("action=downloads"));
        assert!(html.contains(">Descargas</span>"));
        assert!(html.contains("action=updates"));
        assert!(html.contains(">Actualizaciones</span>"));
        assert!(html.contains("action=passwords"));
        assert!(html.contains(">Contraseñas</span>"));
        assert!(html.contains("action=profiles"));
        assert!(html.contains(">Perfiles</span>"));
        assert!(html.contains("https://rust-lang.org/"));
        assert!(html.contains("https://news.example.net/"));
        // Escapado: nada del contenido dinámico debe inyectar HTML.
        assert!(html.contains("Ejemplo &amp; Cía"));
        assert!(html.contains("https://example.com/a?x=1&amp;y=2"));
        assert!(html.contains("Rust &lt;b&gt;"));
        assert!(!html.contains("Rust <b>"));
        assert!(!html.contains("<b>"));
        assert!(html.contains("id=\"go-row\""));
        assert!(html.contains("data-base=\"https://jupiter.invalid/palette\""));
    }

    #[test]
    fn render_omits_empty_bookmark_and_history_groups() {
        let html = render_page(&sample_tabs(), &[], &[], "Google", &Config::default());
        assert!(html.contains("Pestañas abiertas"));
        assert!(!html.contains(">Marcadores</div>"));
        assert!(!html.contains(">Historial reciente</div>"));
        assert!(html.contains("data-engine=\"Google\""));
    }

    #[test]
    fn render_uses_config_theme_and_keeps_palette_header() {
        let cfg = Config {
            accent: "amber".to_string(),
            page_theme: "sunset".to_string(),
            ..Config::default()
        };
        let html = render_page(&[], &[], &[], "Google", &cfg);
        assert!(html.contains("--accent:#e8962a"));
        assert!(html.contains("--bg:#17100e"));
        assert!(html.contains("<span class=\"tag\">Paleta · Ctrl+K</span>"));
        assert!(!html.contains("<div class=\"brand\">"));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let html = render_page(
            &sample_tabs(),
            &sample_marks(),
            &sample_history(),
            "Google",
            &cfg,
        );
        assert!(html.contains("<title>Palette</title>"));
        assert!(html.contains("Open tabs"));
        assert!(html.contains(">New tab</span>"));
        assert!(html.contains("Move tab left"));
        assert!(html.contains("Palette · Ctrl+K"));
        assert!(html.contains("\"palette.js.open\":\"Open\""));
        cfg.language = "ru".to_string();
        let ru = render_page(
            &sample_tabs(),
            &sample_marks(),
            &sample_history(),
            "Google",
            &cfg,
        );
        assert!(ru.contains("<title>Палитра</title>"));
        assert!(ru.contains("Открытые вкладки"));
        assert!(ru.contains(">Новая вкладка</span>"));
    }

    #[test]
    fn js_keys_and_actions_exist_in_every_catalog() {
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in PALETTE_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
            for (label_key, desc_key, ..) in ACTIONS {
                assert!(keys.contains(*label_key), "falta {label_key} en {}", lang.code);
                assert!(keys.contains(*desc_key), "falta {desc_key} en {}", lang.code);
            }
        }
    }
}
