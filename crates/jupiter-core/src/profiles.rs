//! Perfiles de usuario: varios entornos aislados (config, sesión, historial, marcadores,
//! contraseñas y perfil CEF propios) con cambio desde la página interna `Perfiles`.
//!
//! `profiles.txt` vive en la carpeta de datos base (`base_data_dir()`):
//!   `active=<id>`
//!   `<id>\t<nombre>` por perfil.
//! El perfil `default` («Principal») usa la carpeta base tal cual (compatibilidad con los datos
//! existentes); el resto vive en `<base>/profiles/<id>`. Cambiar de perfil guarda `active` y
//! relanza Jupiter para que CEF arranque con la nueva carpeta de datos.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::html::parse_query;

/// Título de la página interna.
pub const TITLE: &str = "Perfiles";
/// URL interna de la página de perfiles.
pub const ACTION_BASE: &str = "https://jupiter.invalid/profiles";
/// Prefijo de las URLs de acción de perfiles.
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/profiles?";
/// Id del perfil principal (usa la carpeta de datos base sin subcarpeta).
pub const DEFAULT_ID: &str = "default";
/// Nombre inicial del perfil principal.
pub const DEFAULT_NAME: &str = "Principal";

const MAX_NAME_CHARS: usize = 32;
const MAX_PROFILES: usize = 20;
const MAX_SLUG_CHARS: usize = 24;

/// Un perfil de datos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

/// Conjunto de perfiles y cuál está activo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSet {
    pub active: String,
    pub list: Vec<Profile>,
}

impl Default for ProfileSet {
    fn default() -> Self {
        Self {
            active: DEFAULT_ID.to_string(),
            list: vec![Profile {
                id: DEFAULT_ID.to_string(),
                name: DEFAULT_NAME.to_string(),
            }],
        }
    }
}

impl ProfileSet {
    pub fn active_name(&self) -> String {
        self.list
            .iter()
            .find(|p| p.id == self.active)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| DEFAULT_NAME.to_string())
    }
}

/// `true` si el id es seguro para usarlo como nombre de carpeta (`[a-z0-9-]`, sin guiones en
/// los extremos, máximo 32).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && id.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-')
        && !id.ends_with('-')
}

fn truncate_name(name: &str) -> String {
    name.chars()
        .take(MAX_NAME_CHARS)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Parsea `profiles.txt`; si faltan el perfil `default` o un activo válido, los restaura.
pub fn parse_profiles(text: &str) -> ProfileSet {
    let mut set = ProfileSet {
        active: DEFAULT_ID.to_string(),
        list: Vec::new(),
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(active) = line.strip_prefix("active=") {
            let active = active.trim();
            if valid_id(active) {
                set.active = active.to_string();
            }
            continue;
        }
        let Some((id, name)) = line.split_once('\t') else {
            continue;
        };
        let id = id.trim();
        let name = truncate_name(name);
        if !valid_id(id) || name.is_empty() || set.list.iter().any(|p| p.id == id) {
            continue;
        }
        set.list.push(Profile {
            id: id.to_string(),
            name,
        });
        if set.list.len() >= MAX_PROFILES {
            break;
        }
    }
    if !set.list.iter().any(|p| p.id == DEFAULT_ID) {
        set.list.insert(
            0,
            Profile {
                id: DEFAULT_ID.to_string(),
                name: DEFAULT_NAME.to_string(),
            },
        );
    }
    if !set.list.iter().any(|p| p.id == set.active) {
        set.active = DEFAULT_ID.to_string();
    }
    set
}

/// Serializa el conjunto de perfiles a `profiles.txt`.
pub fn format_profiles(set: &ProfileSet) -> String {
    let mut out = format!("active={}\n", set.active);
    for profile in &set.list {
        let name = profile.name.replace(['\t', '\n', '\r'], " ");
        out.push_str(&format!("{}\t{}\n", profile.id, name.trim()));
    }
    out
}

/// Lee `profiles.txt` de la carpeta base (si no existe, perfil Principal por defecto).
pub fn load_from(base: &Path) -> ProfileSet {
    match std::fs::read_to_string(base.join("profiles.txt")) {
        Ok(text) => parse_profiles(&text),
        Err(_) => ProfileSet::default(),
    }
}

/// Guarda `profiles.txt` en la carpeta base.
pub fn save_to(base: &Path, set: &ProfileSet) -> Result<(), String> {
    std::fs::create_dir_all(base).map_err(|_| "no se pudo crear la carpeta de datos".to_string())?;
    std::fs::write(base.join("profiles.txt"), format_profiles(set))
        .map_err(|_| "no se pudo escribir profiles.txt".to_string())
}

/// Carpeta de datos de un perfil (`default` → base; otro → `<base>/profiles/<id>`).
pub fn profile_dir(base: &Path, id: &str) -> PathBuf {
    if id == DEFAULT_ID || !valid_id(id) {
        base.to_path_buf()
    } else {
        base.join("profiles").join(id)
    }
}

/// Carpeta de datos del perfil activo.
pub fn data_dir_for(base: &Path, set: &ProfileSet) -> PathBuf {
    profile_dir(base, &set.active)
}

fn normalize_name(name: &str, lang: crate::i18n::Lang) -> Result<String, String> {
    let cleaned: String = name.chars().filter(|c| !c.is_control()).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        return Err(crate::i18n::t(lang, "profiles.err_empty_name").to_string());
    }
    if cleaned.chars().count() > MAX_NAME_CHARS {
        return Err(crate::i18n::tf(
            lang,
            "profiles.err_name_too_long",
            &[&MAX_NAME_CHARS.to_string()],
        ));
    }
    Ok(cleaned.to_string())
}

/// Convierte un nombre en id de carpeta (`Mi Perfil 2` → `mi-perfil-2`).
pub fn slugify(name: &str) -> Option<String> {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.trim().to_lowercase().chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            'ñ' => Some('n'),
            'ç' => Some('c'),
            c if c.is_ascii_alphanumeric() => Some(c),
            c if c.is_whitespace() || c == '-' || c == '_' || c == '.' => {
                if !out.is_empty() && !dash {
                    dash = true;
                }
                continue;
            }
            _ => continue,
        };
        if let Some(c) = mapped {
            if dash && out.len() < MAX_SLUG_CHARS {
                out.push('-');
            }
            dash = false;
            if out.len() < MAX_SLUG_CHARS {
                out.push(c);
            }
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn unique_id(set: &ProfileSet, slug: &str) -> String {
    if !set.list.iter().any(|p| p.id == slug) {
        return slug.to_string();
    }
    for n in 2..1000 {
        let candidate = format!("{slug}-{n}");
        if !set.list.iter().any(|p| p.id == candidate) {
            return candidate;
        }
    }
    slug.to_string()
}

/// Crea un perfil nuevo (sin activarlo).
pub fn create_profile(set: &mut ProfileSet, name: &str) -> Result<Profile, String> {
    create_profile_lang(set, name, crate::i18n::spanish())
}

/// Como [`create_profile`] con los mensajes de error en el idioma indicado.
pub fn create_profile_lang(
    set: &mut ProfileSet,
    name: &str,
    lang: crate::i18n::Lang,
) -> Result<Profile, String> {
    let name = normalize_name(name, lang)?;
    if set
        .list
        .iter()
        .any(|p| p.name.to_lowercase() == name.to_lowercase())
    {
        return Err(crate::i18n::t(lang, "profiles.err_duplicate").to_string());
    }
    if set.list.len() >= MAX_PROFILES {
        return Err(crate::i18n::tf(
            lang,
            "profiles.err_max",
            &[&MAX_PROFILES.to_string()],
        ));
    }
    let slug = slugify(&name).ok_or_else(|| {
        crate::i18n::t(lang, "profiles.err_need_letters").to_string()
    })?;
    let id = unique_id(set, &slug);
    let profile = Profile {
        id,
        name,
    };
    set.list.push(profile.clone());
    Ok(profile)
}

/// Renombra un perfil existente (su carpeta/id no cambia).
pub fn rename_profile(set: &mut ProfileSet, id: &str, new_name: &str) -> Result<(), String> {
    rename_profile_lang(set, id, new_name, crate::i18n::spanish())
}

/// Como [`rename_profile`] con los mensajes de error en el idioma indicado.
pub fn rename_profile_lang(
    set: &mut ProfileSet,
    id: &str,
    new_name: &str,
    lang: crate::i18n::Lang,
) -> Result<(), String> {
    let name = normalize_name(new_name, lang)?;
    if set
        .list
        .iter()
        .any(|p| p.id != id && p.name.to_lowercase() == name.to_lowercase())
    {
        return Err(crate::i18n::t(lang, "profiles.err_duplicate").to_string());
    }
    let Some(profile) = set.list.iter_mut().find(|p| p.id == id) else {
        return Err(crate::i18n::t(lang, "profiles.err_not_found").to_string());
    };
    profile.name = name;
    Ok(())
}

/// Elimina un perfil (nunca el Principal ni el activo). Devuelve su id para borrar la carpeta.
pub fn remove_profile(set: &mut ProfileSet, id: &str) -> Result<String, String> {
    remove_profile_lang(set, id, crate::i18n::spanish())
}

/// Como [`remove_profile`] con los mensajes de error en el idioma indicado.
pub fn remove_profile_lang(
    set: &mut ProfileSet,
    id: &str,
    lang: crate::i18n::Lang,
) -> Result<String, String> {
    let Some(profile) = set.list.iter().find(|p| p.id == id) else {
        return Err(crate::i18n::t(lang, "profiles.err_not_found").to_string());
    };
    if id == DEFAULT_ID {
        return Err(crate::i18n::t(lang, "profiles.err_default_delete").to_string());
    }
    if set.active == id {
        return Err(crate::i18n::t(lang, "profiles.err_active_delete").to_string());
    }
    let removed = profile.id.clone();
    set.list.retain(|p| p.id != id);
    Ok(removed)
}

/// Cambia el perfil activo. Devuelve `Ok(true)` si cambió (hay que reiniciar) o `Ok(false)` si
/// ya estaba activo.
pub fn set_active_profile(set: &mut ProfileSet, id: &str) -> Result<bool, String> {
    set_active_profile_lang(set, id, crate::i18n::spanish())
}

/// Como [`set_active_profile`] con los mensajes de error en el idioma indicado.
pub fn set_active_profile_lang(
    set: &mut ProfileSet,
    id: &str,
    lang: crate::i18n::Lang,
) -> Result<bool, String> {
    if !set.list.iter().any(|p| p.id == id) {
        return Err(crate::i18n::t(lang, "profiles.err_not_found").to_string());
    }
    if set.active == id {
        return Ok(false);
    }
    set.active = id.to_string();
    Ok(true)
}

/// Resultado puro de aplicar una acción de la página de perfiles sobre un `ProfileSet`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueryOutcome {
    pub notice: Option<String>,
    pub changed: bool,
    pub restart: bool,
    pub removed_id: Option<String>,
}

/// Aplica `?create=1&name=`, `?rename=<id>&name=`, `?del=<id>` o `?switch=<id>` sobre el set.
pub fn apply_query(set: &mut ProfileSet, query: &str) -> QueryOutcome {
    apply_query_lang(set, query, crate::i18n::spanish())
}

/// Como [`apply_query`] con los avisos en el idioma indicado.
pub fn apply_query_lang(
    set: &mut ProfileSet,
    query: &str,
    lang: crate::i18n::Lang,
) -> QueryOutcome {
    let pairs = parse_query(query);
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    let mut outcome = QueryOutcome::default();
    if get("create").is_some() {
        let name = get("name").unwrap_or("");
        outcome.notice = Some(match create_profile_lang(set, name, lang) {
            Ok(profile) => {
                outcome.changed = true;
                crate::i18n::tf(lang, "profiles.created", &[&profile.name])
            }
            Err(err) => crate::i18n::tf(lang, "profiles.create_failed", &[&err]),
        });
        return outcome;
    }
    if let Some(id) = get("rename") {
        let name = get("name").unwrap_or("");
        outcome.notice = Some(match rename_profile_lang(set, id, name, lang) {
            Ok(()) => {
                outcome.changed = true;
                crate::i18n::t(lang, "profiles.renamed").to_string()
            }
            Err(err) => crate::i18n::tf(lang, "profiles.rename_failed", &[&err]),
        });
        return outcome;
    }
    if let Some(id) = get("del") {
        outcome.notice = Some(match remove_profile_lang(set, id, lang) {
            Ok(removed) => {
                outcome.changed = true;
                outcome.removed_id = Some(removed);
                crate::i18n::t(lang, "profiles.deleted").to_string()
            }
            Err(err) => crate::i18n::tf(lang, "profiles.delete_failed", &[&err]),
        });
        return outcome;
    }
    if let Some(id) = get("switch") {
        outcome.notice = Some(match set_active_profile_lang(set, id, lang) {
            Ok(true) => {
                outcome.changed = true;
                outcome.restart = true;
                crate::i18n::tf(lang, "profiles.switching", &[&set.active_name()])
            }
            Ok(false) => {
                crate::i18n::tf(lang, "profiles.already_active", &[&set.active_name()])
            }
            Err(err) => crate::i18n::tf(lang, "profiles.switch_failed", &[&err]),
        });
        return outcome;
    }
    outcome
}

/// Aplica una acción real: lee/guarda `profiles.txt` en la carpeta base y borra la carpeta de
/// un perfil eliminado. Devuelve `(aviso, hay_que_reiniciar)`.
pub fn apply_action(query: &str) -> (Option<String>, bool) {
    let base = crate::config::base_data_dir();
    let mut set = load_from(&base);
    let lang = crate::i18n::active();
    let outcome = apply_query_lang(&mut set, query, lang);
    if outcome.changed
        && let Err(err) = save_to(&base, &set) {
            return (
                Some(crate::i18n::tf(lang, "profiles.save_failed", &[&err])),
                false,
            );
        }
    if let Some(id) = &outcome.removed_id
        && id != DEFAULT_ID && valid_id(id) {
            let dir = profile_dir(&base, id);
            if dir != base {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    (outcome.notice, outcome.restart)
}

// ---------------------------------------------------------------------------
// Página interna
// ---------------------------------------------------------------------------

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

const ICON_USERS: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="8.2" r="3.2"/><path d="M3.2 19c.6-3.1 2.9-4.8 5.8-4.8s5.2 1.7 5.8 4.8"/><path d="M15.4 5.4a3 3 0 0 1 0 5.6M17.4 14.5c2 .5 3.2 1.9 3.6 4.5"/></svg>"#;

const PAGE_STYLE: &str = r#"
.shell{max-width:900px}
.card{padding:20px 22px;margin-bottom:14px}
.card-head{display:flex;align-items:center;gap:12px;margin-bottom:4px}
.card-icon{width:36px;height:36px;border-radius:12px;display:grid;place-items:center;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);flex:0 0 auto}
.card-icon svg{width:18px;height:18px}
h2{margin:0;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#c9cfdd;font-weight:750}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:12.5px;font-weight:600}
.profiles{list-style:none;margin:12px 0 0;padding:0;display:flex;flex-direction:column;gap:8px}
.profile{display:flex;justify-content:space-between;align-items:center;gap:14px;flex-wrap:wrap;padding:12px 14px;border-radius:13px;border:1px solid var(--border);background:rgba(255,255,255,.025)}
.profile.active{border-color:rgba(var(--accent-rgb),.42);background:rgba(var(--accent-rgb),.07)}
.profile-main{display:flex;flex-direction:column;gap:2px;min-width:170px;flex:1}
.profile-title{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.profile-title strong{font-size:14.5px;color:var(--text-strong)}
.badge{display:inline-flex;align-items:center;padding:3px 9px;border-radius:999px;font-size:10.5px;font-weight:700;letter-spacing:.04em;text-transform:uppercase;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2))}
.profile-path{font-size:11.5px;color:var(--muted)}
.profile-actions{display:flex;gap:6px;align-items:center;flex-wrap:wrap}
.rename{display:flex;gap:6px;align-items:center}
.rename input{height:34px;width:150px;border-radius:10px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:12.5px;padding:0 10px;outline:none;font-family:inherit}
.rename input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16)}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;height:34px;padding:0 13px;border-radius:10px;border:1px solid transparent;font-size:12px;font-weight:700;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));cursor:pointer;font-family:inherit;text-decoration:none}
.mini{display:inline-flex;align-items:center;height:34px;padding:0 11px;border-radius:10px;border:1px solid var(--border);background:rgba(255,255,255,.04);color:#c9cfdd;font-size:11.5px;font-weight:650;cursor:pointer;text-decoration:none;font-family:inherit}
.mini:hover{color:#fff;border-color:rgba(var(--accent-rgb),.5);background:rgba(var(--accent-rgb),.10)}
.mini.danger:hover{color:#fff;border-color:rgba(255,107,107,.55);background:rgba(255,107,107,.16)}
.form{display:flex;flex-direction:column;gap:12px;margin-top:12px}
.field{display:flex;flex-direction:column;gap:5px;font-size:12px;color:var(--muted);font-weight:600}
.field input{height:38px;border-radius:11px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:13px;padding:0 12px;outline:none;font-family:inherit;width:100%}
.field input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16)}
.actions{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.hint-sec{margin:12px 0 0;color:var(--muted);font-size:12px;line-height:1.55}
code{font-family:ui-monospace,Consolas,monospace}
"#;

/// Genera el HTML de la página de perfiles (función pura para pruebas).
pub fn render_page(
    set: &ProfileSet,
    notice: Option<&str>,
    cfg: &Config,
    brand_tag: &str,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(6144);
    html.push_str(&crate::page_theme::page_start_config(
        tr("profiles.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    let count = set.list.len().to_string();
    let active_name = set.active_name();
    let subtitle = if set.list.len() == 1 {
        tf("profiles.subtitle_one", &[&count, &active_name])
    } else {
        tf("profiles.subtitle_many", &[&count, &active_name])
    };
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        escape_html(tr("profiles.eyebrow")),
        escape_html(tr("profiles.title")),
        escape_html(&subtitle)
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }

    html.push_str(&format!(
        "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_USERS}</span><h2>{}</h2></div><ul class=\"profiles\">",
        escape_html(tr("profiles.profiles_card"))
    ));
    for profile in &set.list {
        let id = escape_html(&profile.id);
        let raw_name = profile.name.as_str();
        let name = escape_html(raw_name);
        let is_active = profile.id == set.active;
        let is_default = profile.id == DEFAULT_ID;
        let class = if is_active { "profile active" } else { "profile" };
        let path = if is_default {
            escape_html(tr("profiles.main_data_dir"))
        } else {
            format!("profiles/{}", escape_html(&profile.id))
        };
        html.push_str(&format!(
            "<li class=\"{class}\"><div class=\"profile-main\"><div class=\"profile-title\"><strong>{name}</strong>"
        ));
        if is_active {
            html.push_str(&format!(
                "<span class=\"badge\">{}</span>",
                escape_html(tr("profiles.active_badge"))
            ));
        }
        html.push_str(&format!(
            "</div><span class=\"profile-path\">{path}</span></div><div class=\"profile-actions\">"
        ));
        if !is_active {
            html.push_str(&format!(
                "<a class=\"btn\" href=\"{ACTION_PREFIX}switch={id}\" onclick=\"return confirm('{}')\">{}</a>",
                escape_html(tr("profiles.switch_confirm")),
                escape_html(tr("profiles.switch_btn"))
            ));
        }
        let rename_aria = escape_html(&tf("profiles.rename_aria", &[raw_name]));
        html.push_str(&format!(
            "<form class=\"rename\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"hidden\" name=\"rename\" value=\"{id}\"><input type=\"text\" name=\"name\" value=\"{name}\" maxlength=\"32\" aria-label=\"{rename_aria}\" autocomplete=\"off\"><button class=\"mini\" type=\"submit\">{}</button></form>",
            escape_html(tr("profiles.rename_btn"))
        ));
        if !is_active && !is_default {
            html.push_str(&format!(
                "<a class=\"mini danger\" href=\"{ACTION_PREFIX}del={id}\" onclick=\"return confirm('{}')\">{}</a>",
                escape_html(tr("profiles.delete_confirm")),
                escape_html(tr("profiles.delete_btn"))
            ));
        }
        html.push_str("</div></li>");
    }
    html.push_str("</ul></section>");

    html.push_str(&format!(
        "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_USERS}</span><h2>{}</h2></div><form class=\"form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"hidden\" name=\"create\" value=\"1\"><label class=\"field\"><span>{}</span><input type=\"text\" name=\"name\" required maxlength=\"32\" placeholder=\"{}\" autocomplete=\"off\"></label><div class=\"actions\"><button class=\"btn\" type=\"submit\">{}</button></div></form>",
        escape_html(tr("profiles.create_card")),
        escape_html(tr("profiles.name_label")),
        escape_html(tr("profiles.name_placeholder")),
        escape_html(tr("profiles.create_btn"))
    ));
    html.push_str(&format!(
        "<p class=\"hint-sec\">{}</p></section>",
        tr("profiles.hint")
    ));
    html.push_str("</main></body></html>");
    html
}

/// URL `data:` de la página de perfiles.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    page_url_with_notice("", cfg, brand_tag)
}

/// URL `data:` de la página de perfiles con un aviso.
pub fn page_url_with_notice(notice: &str, cfg: &Config, brand_tag: &str) -> String {
    let base = crate::config::base_data_dir();
    let set = load_from(&base);
    let notice = if notice.trim().is_empty() {
        None
    } else {
        Some(notice)
    };
    crate::html::data_url(&render_page(&set, notice, cfg, brand_tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format_roundtrip_and_defaults() {
        let set = ProfileSet {
            active: "trabajo".to_string(),
            list: vec![
                Profile {
                    id: "default".to_string(),
                    name: "Personal".to_string(),
                },
                Profile {
                    id: "trabajo".to_string(),
                    name: "Trabajo & Cía".to_string(),
                },
            ],
        };
        let text = format_profiles(&set);
        assert_eq!(parse_profiles(&text), set);
        let fallback = parse_profiles("active=../evil\n../evil\tMalo\nsin-tab\n");
        assert_eq!(fallback, ProfileSet::default());
        let partial = parse_profiles("active=otro\notro\tOtro\n");
        assert_eq!(partial.active, "otro");
        assert_eq!(partial.list.len(), 2);
        assert_eq!(partial.list[0].id, DEFAULT_ID);
        assert_eq!(partial.list[1].name, "Otro");
    }

    #[test]
    fn slugify_and_profile_crud() {
        assert_eq!(slugify("Trabajo"), Some("trabajo".to_string()));
        assert_eq!(slugify("Mi Perfil 2"), Some("mi-perfil-2".to_string()));
        assert_eq!(slugify("Ñandú ácido"), Some("nandu-acido".to_string()));
        assert_eq!(slugify("  --hola__mundo-- "), Some("hola-mundo".to_string()));
        assert_eq!(slugify("!!!"), None);
        assert!(valid_id("default"));
        assert!(valid_id("trabajo-2"));
        assert!(!valid_id("../evil"));
        assert!(!valid_id("-x"));
        assert!(!valid_id("Mayus"));

        let mut set = ProfileSet::default();
        let created = create_profile(&mut set, "Trabajo").unwrap();
        assert_eq!(created.id, "trabajo");
        assert_eq!(set.active, DEFAULT_ID);
        assert!(create_profile(&mut set, "trabajo").is_err());
        let second = create_profile(&mut set, "Trabajo").is_err();
        assert!(second);
        let other = create_profile(&mut set, "Otro trabajo").unwrap();
        assert_eq!(other.id, "otro-trabajo");
        assert!(rename_profile(&mut set, "trabajo", "Oficina").is_ok());
        assert!(rename_profile(&mut set, "trabajo", "Oficina").is_ok());
        assert!(rename_profile(&mut set, "default", "OFICINA").is_err());
        assert!(remove_profile(&mut set, DEFAULT_ID).is_err());
        assert!(remove_profile(&mut set, "nope").is_err());
        assert!(set_active_profile(&mut set, "trabajo").unwrap());
        assert!(!set_active_profile(&mut set, "trabajo").unwrap());
        assert!(remove_profile(&mut set, "trabajo").is_err());
        let removed = remove_profile(&mut set, "nope");
        assert!(removed.is_err());
        assert_eq!(set.active_name(), "Oficina");
        assert_eq!(remove_profile(&mut set, "otro-trabajo").unwrap(), "otro-trabajo");
        assert_eq!(set.list.len(), 2);
    }

    #[test]
    fn apply_query_creates_renames_deletes_and_switches() {
        let mut set = ProfileSet::default();
        let out = apply_query(&mut set, "create=1&name=Estudio");
        assert!(out.changed && !out.restart);
        assert!(out.notice.unwrap().contains("Estudio"));
        assert_eq!(set.list.len(), 2);

        let out = apply_query(&mut set, "rename=estudio&name=Estudio+2026");
        assert!(out.changed);
        assert_eq!(set.list[1].name, "Estudio 2026");

        let out = apply_query(&mut set, "switch=estudio");
        assert!(out.changed && out.restart);
        assert_eq!(set.active, "estudio");

        let out = apply_query(&mut set, "del=default");
        assert!(!out.changed && out.removed_id.is_none());
        assert!(out.notice.unwrap().contains("Principal"));

        let out = apply_query(&mut set, "del=estudio");
        assert!(!out.changed);
        assert!(out.notice.unwrap().contains("activo"));

        let out = apply_query(&mut set, "switch=default");
        assert!(out.changed && out.restart);
        assert_eq!(set.active, DEFAULT_ID);
        let out = apply_query(&mut set, "switch=default");
        assert!(!out.changed && !out.restart);

        let out = apply_query(&mut set, "del=estudio");
        assert!(out.changed);
        assert_eq!(out.removed_id.as_deref(), Some("estudio"));
        assert_eq!(set.list.len(), 1);
        assert_eq!(apply_query(&mut set, "nada=1").notice, None);
    }

    #[test]
    fn profile_dirs_are_safe() {
        let base = Path::new("/datos");
        assert_eq!(profile_dir(base, "default"), base);
        assert_eq!(profile_dir(base, "trabajo"), base.join("profiles").join("trabajo"));
        assert_eq!(profile_dir(base, "../evil"), base);
        let set = ProfileSet {
            active: "trabajo".to_string(),
            list: vec![],
        };
        assert_eq!(data_dir_for(base, &set), base.join("profiles").join("trabajo"));
    }

    #[test]
    fn render_lists_profiles_with_safe_actions_and_escapes() {
        let cfg = Config::default();
        let set = ProfileSet {
            active: "default".to_string(),
            list: vec![
                Profile {
                    id: "default".to_string(),
                    name: "Principal".to_string(),
                },
                Profile {
                    id: "tra-bajo".to_string(),
                    name: "Tra <b>& \"bajo\"".to_string(),
                },
            ],
        };
        let html = render_page(&set, Some("Aviso <x>"), &cfg, "CEF");
        assert!(html.contains("<title>Perfiles</title>"));
        assert!(html.contains("2 perfiles · activo: Principal"));
        assert!(html.contains("Aviso &lt;x&gt;"));
        assert!(html.contains("class=\"profile active\""));
        assert!(html.contains("<span class=\"badge\">Activo</span>"));
        assert!(html.contains("profiles/tra-bajo"));
        assert!(html.contains("Tra &lt;b&gt;&amp; &quot;bajo&quot;"));
        assert!(!html.contains("Tra <b>"));
        assert!(html.contains("href=\"https://jupiter.invalid/profiles?switch=tra-bajo\""));
        assert!(html.contains("name=\"rename\" value=\"tra-bajo\""));
        assert!(html.contains("href=\"https://jupiter.invalid/profiles?del=tra-bajo\""));
        assert!(!html.contains("del=default"));
        assert!(html.contains("name=\"create\" value=\"1\""));
        assert!(html.contains("onclick=\"return confirm("));
        assert!(!html.contains("Tra <b>"));
        let only_default = render_page(&ProfileSet::default(), None, &cfg, "CEF");
        assert!(only_default.contains("1 perfil · activo: Principal"));
        assert!(!only_default.contains("?switch="));
        assert!(!only_default.contains("?del="));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let set = ProfileSet {
            active: "default".to_string(),
            list: vec![
                Profile {
                    id: "default".to_string(),
                    name: "Principal".to_string(),
                },
                Profile {
                    id: "work".to_string(),
                    name: "Work".to_string(),
                },
            ],
        };
        let html = render_page(&set, Some("Notice"), &cfg, "CEF");
        assert!(html.contains("<title>Profiles</title>"));
        assert!(html.contains("2 profiles · active: Principal"));
        assert!(html.contains("Create profile"));
        assert!(html.contains("New name for Work"));
        assert!(html.contains("Switch profile?"));
        let mut out_set = ProfileSet::default();
        let out = apply_query_lang(&mut out_set, "del=default", crate::i18n::english());
        assert!(out.notice.unwrap().contains("cannot be deleted"));
        cfg.language = "ru".to_string();
        let ru = render_page(&set, None, &cfg, "CEF");
        assert!(ru.contains("<title>Профили</title>"));
        assert!(ru.contains("Создать профиль"));
        assert!(ru.contains("Использовать"));
        let mut ru_set = ProfileSet::default();
        let out = apply_query_lang(&mut ru_set, "create=1&name=Work", crate::i18n::by_code("ru").unwrap());
        assert!(out.notice.unwrap().contains("Профиль"));
    }
}
