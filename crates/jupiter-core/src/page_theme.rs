//! Tema visual compartido por las páginas internas HTML (nueva pestaña, historial,
//! marcadores, ajustes, Escudos y paleta): tokens, acento, fondos, tarjetas, pills,
//! búsqueda y estados vacíos.
//!
//! Sin servidor ni recursos externos: solo CSS/HTML autocontenido al estilo OpenCode / ytm-rs.

use std::sync::OnceLock;

use crate::config::Config;

/// Acento por defecto (coincide con los tokens base de `BASE_CSS`).
pub const DEFAULT_ACCENT: &str = "violet";
/// Fondo por defecto de las páginas internas.
pub const DEFAULT_BG: &str = "aurora";

/// Paleta de acento de la interfaz (páginas internas y detalles de la barra nativa).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentPalette {
    pub id: &'static str,
    pub label: &'static str,
    pub accent: &'static str,
    pub accent_2: &'static str,
    pub accent_rgb: &'static str,
    pub accent_2_rgb: &'static str,
    pub text: &'static str,
    pub text_rgb: &'static str,
    pub rgb: [u8; 3],
    pub u32_text: u32,
}

/// Acentos disponibles (ids canónicos de `config.txt`).
pub const ACCENTS: &[AccentPalette] = &[
    AccentPalette {
        id: "violet",
        label: "Violeta",
        accent: "#7c6cff",
        accent_2: "#9fb8ff",
        accent_rgb: "124,108,255",
        accent_2_rgb: "159,184,255",
        text: "#d6d0ff",
        text_rgb: "214,208,255",
        rgb: [0xD6, 0xD0, 0xFF],
        u32_text: 0xFFD6_D0FF,
    },
    AccentPalette {
        id: "blue",
        label: "Azul",
        accent: "#3f8cff",
        accent_2: "#7cc4ff",
        accent_rgb: "63,140,255",
        accent_2_rgb: "124,196,255",
        text: "#cfe4ff",
        text_rgb: "207,228,255",
        rgb: [0xCF, 0xE4, 0xFF],
        u32_text: 0xFFCF_E4FF,
    },
    AccentPalette {
        id: "emerald",
        label: "Esmeralda",
        accent: "#23b58a",
        accent_2: "#7be3bd",
        accent_rgb: "35,181,138",
        accent_2_rgb: "123,227,189",
        text: "#c6f5e3",
        text_rgb: "198,245,227",
        rgb: [0xC6, 0xF5, 0xE3],
        u32_text: 0xFFC6_F5E3,
    },
    AccentPalette {
        id: "amber",
        label: "Ámbar",
        accent: "#e8962a",
        accent_2: "#ffc978",
        accent_rgb: "232,150,42",
        accent_2_rgb: "255,201,120",
        text: "#ffe1b8",
        text_rgb: "255,225,184",
        rgb: [0xFF, 0xE1, 0xB8],
        u32_text: 0xFFFF_E1B8,
    },
    AccentPalette {
        id: "rose",
        label: "Rosa",
        accent: "#e65c8e",
        accent_2: "#ff9fc2",
        accent_rgb: "230,92,142",
        accent_2_rgb: "255,159,194",
        text: "#ffd0e0",
        text_rgb: "255,208,224",
        rgb: [0xFF, 0xD0, 0xE0],
        u32_text: 0xFFFF_D0E0,
    },
];

/// Devuelve la paleta del acento indicado (o la de por defecto si no existe).
pub fn accent_by_id(id: &str) -> &'static AccentPalette {
    ACCENTS
        .iter()
        .find(|palette| palette.id == id)
        .unwrap_or(&ACCENTS[0])
}

/// Fondo de páginas internas disponibles (`config.txt`: `page_theme`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageBackground {
    pub id: &'static str,
    pub label: &'static str,
    pub bg: &'static str,
    pub glow_1: &'static str,
    pub glow_2: &'static str,
}

pub const BACKGROUNDS: &[PageBackground] = &[
    PageBackground {
        id: "aurora",
        label: "Aurora",
        bg: "#0b0d12",
        glow_1: "rgba(var(--accent-rgb),.18)",
        glow_2: "rgba(var(--accent-2-rgb),.10)",
    },
    PageBackground {
        id: "black",
        label: "Negro OLED",
        bg: "#050608",
        glow_1: "transparent",
        glow_2: "transparent",
    },
    PageBackground {
        id: "ocean",
        label: "Océano",
        bg: "#06111a",
        glow_1: "rgba(30,150,220,.20)",
        glow_2: "rgba(50,220,190,.10)",
    },
    PageBackground {
        id: "sunset",
        label: "Atardecer",
        bg: "#17100e",
        glow_1: "rgba(255,138,76,.18)",
        glow_2: "rgba(230,92,142,.10)",
    },
];

/// Devuelve el fondo indicado (o el de por defecto si no existe).
pub fn background_by_id(id: &str) -> &'static PageBackground {
    BACKGROUNDS
        .iter()
        .find(|bg| bg.id == id)
        .unwrap_or(&BACKGROUNDS[0])
}

/// JSON embebido con los presets de tema propios de Jupiter (sin red ni FS en runtime).
const EMBEDDED_PRESETS_JSON: &str = include_str!("../assets/themes/presets.json");

/// Preset de tema embebido: paleta completa validada al cargar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePreset {
    pub id: String,
    pub name: String,
    pub description: String,
    /// `true` para fondo oscuro; `false` activa los tokens de esquema claro.
    pub dark: bool,
    pub accent: String,
    pub accent_2: String,
    pub accent_text: String,
    pub bg: String,
}

fn json_required_str(
    obj: &serde_json::Map<String, serde_json::Value>,
    key: &str,
    ctx: &str,
) -> Result<String, String> {
    let value = obj
        .get(key)
        .ok_or_else(|| format!("{ctx}: falta `{key}`"))?;
    let text = value
        .as_str()
        .ok_or_else(|| format!("{ctx}: `{key}` debe ser texto"))?
        .trim();
    if text.is_empty() {
        return Err(format!("{ctx}: `{key}` no puede estar vacío"));
    }
    Ok(text.to_string())
}

/// Parsea y valida el JSON de presets (función pura para pruebas).
///
/// Exige la lista `presets`, ids únicos con caracteres `[a-z0-9-]`, nombres no vacíos,
/// colores `#RRGGBB` válidos y al menos un preset. `description` es opcional (vacía por
/// defecto) y `dark` es opcional (verdadero por defecto).
pub fn parse_theme_presets(json: &str) -> Result<Vec<ThemePreset>, String> {
    let root: serde_json::Value =
        serde_json::from_str(json).map_err(|err| format!("JSON inválido: {err}"))?;
    let list = root
        .get("presets")
        .and_then(|value| value.as_array())
        .ok_or_else(|| "falta la lista `presets`".to_string())?;
    if list.is_empty() {
        return Err("la lista `presets` está vacía".to_string());
    }
    let mut out = Vec::with_capacity(list.len());
    let mut seen = std::collections::HashSet::new();
    for (index, item) in list.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or_else(|| format!("preset #{index}: debe ser un objeto"))?;
        let id = json_required_str(obj, "id", &format!("preset #{index}"))?;
        let ctx = format!("preset `{id}`");
        if !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || id.starts_with('-')
            || id.ends_with('-')
        {
            return Err(format!("{ctx}: id inválido (usa [a-z0-9-])"));
        }
        if !seen.insert(id.clone()) {
            return Err(format!("{ctx}: id duplicado"));
        }
        let name = json_required_str(obj, "name", &ctx)?;
        let description = match obj.get("description") {
            Some(value) => value
                .as_str()
                .ok_or_else(|| format!("{ctx}: `description` debe ser texto"))?
                .trim()
                .to_string(),
            None => String::new(),
        };
        let dark = match obj.get("dark") {
            Some(value) => value
                .as_bool()
                .ok_or_else(|| format!("{ctx}: `dark` debe ser booleano"))?,
            None => true,
        };
        let color = |key: &str| -> Result<String, String> {
            let raw = json_required_str(obj, key, &ctx)?;
            parse_hex_color(&raw)
                .map(|(hex, _, _)| hex)
                .ok_or_else(|| format!("{ctx}: `{key}` no es un color #RRGGBB válido"))
        };
        let accent = color("accent")?;
        let accent_2 = color("accent_2")?;
        let accent_text = color("accent_text")?;
        let bg = color("bg")?;
        out.push(ThemePreset {
            id,
            name,
            description,
            dark,
            accent,
            accent_2,
            accent_text,
            bg,
        });
    }
    Ok(out)
}

static PRESETS: OnceLock<Vec<ThemePreset>> = OnceLock::new();

/// Presets embebidos, parseados y validados una sola vez por proceso.
pub fn presets() -> &'static [ThemePreset] {
    PRESETS
        .get_or_init(|| {
            parse_theme_presets(EMBEDDED_PRESETS_JSON)
                .unwrap_or_else(|err| panic!("presets de tema embebidos inválidos: {err}"))
        })
        .as_slice()
}

/// Busca un preset por id (sin distinguir mayúsculas ni espacios alrededor).
pub fn preset_by_id(id: &str) -> Option<&'static ThemePreset> {
    let id = id.trim();
    if id.is_empty() {
        return None;
    }
    presets()
        .iter()
        .find(|preset| preset.id.eq_ignore_ascii_case(id))
}

/// Normaliza un id de preset para `config.txt` y Ajustes:
/// vacío/`none`/`ninguno`/`ninguna` → `Some("")` (sin preset); id conocido → `Some(id)`;
/// desconocido → `None` (no se aplica ni se sobrescribe lo anterior).
pub fn normalize_preset_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("none")
        || trimmed.eq_ignore_ascii_case("ninguno")
        || trimmed.eq_ignore_ascii_case("ninguna")
    {
        return Some(String::new());
    }
    preset_by_id(trimmed).map(|preset| preset.id.clone())
}

/// Sobrescritura opcional de colores del tema definida por el usuario en `theme.conf`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeOverride {
    pub accent: Option<String>,
    pub accent_2: Option<String>,
    pub accent_text: Option<String>,
    pub bg: Option<String>,
}

impl ThemeOverride {
    pub fn is_empty(&self) -> bool {
        self.accent.is_none()
            && self.accent_2.is_none()
            && self.accent_text.is_none()
            && self.bg.is_none()
    }
}

fn parse_hex_color(value: &str) -> Option<(String, [u8; 3], String)> {
    let hex = value.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((
        format!("#{r:02x}{g:02x}{b:02x}"),
        [r, g, b],
        format!("{r},{g},{b}"),
    ))
}

fn rgb_str([r, g, b]: [u8; 3]) -> String {
    format!("{r},{g},{b}")
}

fn hex_str([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn lighten([r, g, b]: [u8; 3], amount: f32) -> [u8; 3] {
    let t = amount.clamp(0.0, 1.0);
    let mix = |c: u8| ((c as f32) * (1.0 - t) + 255.0 * t).round() as u8;
    [mix(r), mix(g), mix(b)]
}

/// Parsea `theme.conf`: líneas `clave=valor`, `#` al inicio es comentario; acepta `accent`,
/// `accent_2`, `accent_text` y `bg` con valores `#RRGGBB`. Ignora claves/valores inválidos.
pub fn parse_theme_override(text: &str) -> ThemeOverride {
    let mut out = ThemeOverride::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some((hex, _, _)) = parse_hex_color(value) else {
            continue;
        };
        match key.trim() {
            "accent" => out.accent = Some(hex),
            "accent_2" => out.accent_2 = Some(hex),
            "accent_text" => out.accent_text = Some(hex),
            "bg" => out.bg = Some(hex),
            _ => {}
        }
    }
    out
}

struct ResolvedTheme {
    accent: String,
    accent_2: String,
    accent_rgb: String,
    accent_2_rgb: String,
    accent_text: String,
    ui_rgb: [u8; 3],
    bg: String,
    bg_rgb: [u8; 3],
    glow_1: String,
    glow_2: String,
    dark: bool,
}

fn resolve_theme(cfg: &Config) -> ResolvedTheme {
    let ov = &cfg.theme_override;
    let preset = preset_by_id(&cfg.theme_preset);

    // 1) Base: preset seleccionado o acento + fondo de config.txt.
    let (base_accent, base_accent_2, base_accent_text, base_bg, base_glow_1, base_glow_2, dark) =
        if let Some(preset) = preset {
            let accent_rgb = parse_hex_color(&preset.accent)
                .map(|(_, rgb, _)| rgb)
                .unwrap_or([0, 0, 0]);
            let accent_2_rgb = parse_hex_color(&preset.accent_2)
                .map(|(_, rgb, _)| rgb)
                .unwrap_or([0, 0, 0]);
            let (glow_1, glow_2) = if preset.dark {
                (
                    format!("rgba({},.18)", rgb_str(accent_rgb)),
                    format!("rgba({},.10)", rgb_str(accent_2_rgb)),
                )
            } else {
                (
                    format!("rgba({},.12)", rgb_str(accent_rgb)),
                    format!("rgba({},.08)", rgb_str(accent_2_rgb)),
                )
            };
            (
                preset.accent.clone(),
                preset.accent_2.clone(),
                preset.accent_text.clone(),
                preset.bg.clone(),
                glow_1,
                glow_2,
                preset.dark,
            )
        } else {
            let a = accent_by_id(&cfg.accent);
            let b = background_by_id(&cfg.page_theme);
            (
                a.accent.to_string(),
                a.accent_2.to_string(),
                a.text.to_string(),
                b.bg.to_string(),
                b.glow_1.to_string(),
                b.glow_2.to_string(),
                true,
            )
        };

    // 2) `theme.conf` del usuario por encima, campo a campo.
    let accent_ov = ov.accent.as_deref().and_then(parse_hex_color);
    let accent_2_ov = ov.accent_2.as_deref().and_then(parse_hex_color);
    let accent_text_ov = ov.accent_text.as_deref().and_then(parse_hex_color);
    let bg_ov = ov.bg.as_deref().and_then(parse_hex_color);

    let base_accent_rgb = parse_hex_color(&base_accent)
        .map(|(_, rgb, _)| rgb)
        .unwrap_or([0, 0, 0]);
    let (accent, accent_rgb, accent_rgb3) = match &accent_ov {
        Some((hex, rgb, rgb_s)) => (hex.clone(), rgb_s.clone(), *rgb),
        None => (
            base_accent,
            rgb_str(base_accent_rgb),
            base_accent_rgb,
        ),
    };
    let (accent_2, accent_2_rgb) = match &accent_2_ov {
        Some((hex, _, rgb_s)) => (hex.clone(), rgb_s.clone()),
        None if accent_ov.is_some() => {
            let rgb = lighten(accent_rgb3, 0.35);
            (hex_str(rgb), rgb_str(rgb))
        }
        None => {
            let rgb = parse_hex_color(&base_accent_2)
                .map(|(_, rgb, _)| rgb)
                .unwrap_or([0, 0, 0]);
            (base_accent_2, rgb_str(rgb))
        }
    };
    let (accent_text, ui_rgb) = match &accent_text_ov {
        Some((hex, rgb, _)) => (hex.clone(), *rgb),
        None if accent_ov.is_some() => {
            let rgb = lighten(accent_rgb3, 0.65);
            (hex_str(rgb), rgb)
        }
        None => {
            let rgb = parse_hex_color(&base_accent_text)
                .map(|(_, rgb, _)| rgb)
                .unwrap_or([0, 0, 0]);
            (base_accent_text, rgb)
        }
    };
    let (bg, bg_rgb) = match &bg_ov {
        Some((hex, rgb, _)) => (hex.clone(), *rgb),
        None => {
            let rgb = parse_hex_color(&base_bg)
                .map(|(_, rgb, _)| rgb)
                .unwrap_or([0, 0, 0]);
            (base_bg, rgb)
        }
    };
    // Con preset o bg propio en theme.conf los brillos se derivan del acento efectivo;
    // sin ellos se conservan los brillos del fondo base (Aurora usa variables CSS).
    let (glow_1, glow_2) = if bg_ov.is_some() || preset.is_some() {
        if dark {
            (
                format!("rgba({accent_rgb},.18)"),
                format!("rgba({accent_2_rgb},.10)"),
            )
        } else {
            (
                format!("rgba({accent_rgb},.12)"),
                format!("rgba({accent_2_rgb},.08)"),
            )
        }
    } else {
        (base_glow_1, base_glow_2)
    };
    ResolvedTheme {
        accent,
        accent_2,
        accent_rgb,
        accent_2_rgb,
        accent_text,
        ui_rgb,
        bg,
        bg_rgb,
        glow_1,
        glow_2,
        dark,
    }
}

fn render_theme_css(theme: &ResolvedTheme) -> String {
    let mut css = format!(
        ":root{{--accent:{};--accent-2:{};--accent-rgb:{};--accent-2-rgb:{};--accent-text:{};--accent-text-rgb:{};--accent-soft:rgba({},.14);--bg:{};--bg-glow-1:{};--bg-glow-2:{};",
        theme.accent,
        theme.accent_2,
        theme.accent_rgb,
        theme.accent_2_rgb,
        theme.accent_text,
        rgb_str(theme.ui_rgb),
        theme.accent_rgb,
        theme.bg,
        theme.glow_1,
        theme.glow_2
    );
    if theme.dark {
        css.push_str("color-scheme:dark;--accent-contrast:#141824;");
    } else {
        let surface = lighten(theme.bg_rgb, 0.55);
        let surface_2 = lighten(theme.bg_rgb, 0.72);
        let surface_3 = lighten(theme.bg_rgb, 0.88);
        css.push_str(&format!(
            "color-scheme:light;--accent-contrast:#ffffff;--surface:{};--surface-2:{};--surface-3:{};--border:rgba(24,28,36,.12);--border-strong:rgba(24,28,36,.22);--text:#232730;--text-strong:#11141a;--muted:#5d6472;--faint:#7b8290;--shadow:0 20px 48px rgba(40,32,18,.14);--success:#1f7a4d;--warning:#8a5a00;--danger:#b3261e;",
            hex_str(surface),
            hex_str(surface_2),
            hex_str(surface_3)
        ));
    }
    css.push('}');
    css
}

/// CSS de tokens efectivo para la configuración (preset, `theme.conf` y esquema claro/oscuro).
pub fn theme_css_for(cfg: &Config) -> String {
    render_theme_css(&resolve_theme(cfg))
}

/// Etiqueta traducida de un acento por su id (`violet`, `blue`, …); si no hay clave,
/// devuelve el propio id.
pub fn accent_label(lang: crate::i18n::Lang, id: &str) -> String {
    let key = match id {
        "violet" => "theme.accent.violet",
        "blue" => "theme.accent.blue",
        "emerald" => "theme.accent.emerald",
        "amber" => "theme.accent.amber",
        "rose" => "theme.accent.rose",
        _ => return id.to_string(),
    };
    crate::i18n::t(lang, key).to_string()
}

/// Etiqueta traducida de un fondo de páginas internas por su id (`aurora`, `black`, …).
pub fn background_label(lang: crate::i18n::Lang, id: &str) -> String {
    let key = match id {
        "aurora" => "theme.bg.aurora",
        "black" => "theme.bg.black",
        "ocean" => "theme.bg.ocean",
        "sunset" => "theme.bg.sunset",
        _ => return id.to_string(),
    };
    crate::i18n::t(lang, key).to_string()
}

/// CSS que sobrescribe los tokens de acento y fondo según el acento/fondo elegidos.
pub fn theme_css(accent_id: &str, bg_id: &str) -> String {
    let cfg = Config {
        accent: accent_id.to_string(),
        page_theme: bg_id.to_string(),
        ..Config::default()
    };
    theme_css_for(&cfg)
}

/// Color de texto/acento efectivo para la barra nativa: `(rgb, argb)`.
pub fn ui_accent(cfg: &Config) -> ([u8; 3], u32) {
    let rgb = resolve_theme(cfg).ui_rgb;
    let argb = 0xFF00_0000
        | ((rgb[0] as u32) << 16)
        | ((rgb[1] as u32) << 8)
        | rgb[2] as u32;
    (rgb, argb)
}

/// Tokens y componentes base que comparten las páginas internas.
pub const BASE_CSS: &str = r#"
:root{
  --bg:#0b0d12;
  --bg-glow-1:rgba(124,108,255,.18);
  --bg-glow-2:rgba(159,184,255,.10);
  --surface:#11131b;
  --surface-2:#191d28;
  --surface-3:#1f2433;
  --border:rgba(255,255,255,.08);
  --border-strong:rgba(255,255,255,.14);
  --text:#eef1f7;
  --text-strong:#fbfcff;
  --muted:#8e96ac;
  --faint:#6f788c;
  --accent:#7c6cff;
  --accent-2:#9fb8ff;
  --accent-rgb:124,108,255;
  --accent-2-rgb:159,184,255;
  --accent-text:#d6d0ff;
  --accent-text-rgb:214,208,255;
  --accent-soft:rgba(124,108,255,.14);
  --accent-contrast:#141824;
  --success:#7ee2a8;
  --warning:#ffd28a;
  --danger:#ff8b8b;
  --shadow:0 24px 70px rgba(0,0,0,.38);
  --radius:18px;
}
*{box-sizing:border-box}
html,body{margin:0;min-height:100%}
html{color-scheme:dark}
body{
  background:
    radial-gradient(900px 520px at 12% -8%,var(--bg-glow-1),transparent 62%),
    radial-gradient(900px 560px at 92% 4%,var(--bg-glow-2),transparent 58%),
    var(--bg);
  color:var(--text);
  font-family:'Segoe UI Variable Text','Segoe UI',system-ui,-apple-system,sans-serif;
  line-height:1.45;
  -webkit-font-smoothing:antialiased;
}
::selection{background:rgba(var(--accent-rgb),.35);color:#fff}
::-webkit-scrollbar{width:12px;height:12px}
::-webkit-scrollbar-track{background:transparent}
::-webkit-scrollbar-thumb{background:#232838;border-radius:999px;border:3px solid var(--bg)}
::-webkit-scrollbar-thumb:hover{background:#30374d}
a{color:inherit}
.shell{max-width:980px;margin:0 auto;padding:22px 26px 72px}
.brand{display:flex;align-items:center;gap:10px;margin-bottom:34px;font-weight:700;letter-spacing:-.01em}
.orb{width:26px;height:26px;border-radius:50%;background:radial-gradient(circle at 34% 28%,#ffe2b0 0%,#f3a35c 42%,#c86f38 76%,#8f4a25 100%);box-shadow:0 0 22px rgba(232,149,74,.42);flex:0 0 auto}
.brand .tag{font-size:10px;letter-spacing:.10em;text-transform:uppercase;color:var(--accent-text);background:rgba(var(--accent-rgb),.12);border:1px solid rgba(var(--accent-rgb),.30);padding:4px 9px;border-radius:999px;font-weight:650}
.page-head{display:flex;align-items:flex-end;justify-content:space-between;gap:22px;flex-wrap:wrap;margin-bottom:22px}
.eyebrow{margin:0 0 7px;color:var(--accent-text);font-size:10.5px;font-weight:700;letter-spacing:.14em;text-transform:uppercase}
h1{margin:0;font-size:34px;line-height:1.08;letter-spacing:-.025em;background:linear-gradient(120deg,var(--text-strong) 20%,var(--accent-text) 62%,var(--accent-2));-webkit-background-clip:text;background-clip:text;color:transparent}
.subtitle{margin:8px 0 0;color:var(--muted);font-size:13.5px}
.search{position:relative;flex:1;min-width:250px;max-width:380px}
.search svg{position:absolute;left:15px;top:50%;transform:translateY(-50%);width:16px;height:16px;color:var(--muted);pointer-events:none}
.search input{width:100%;height:42px;border-radius:13px;border:1px solid var(--border);background:linear-gradient(180deg,var(--surface-2),var(--surface));color:var(--text-strong);font-size:13.5px;padding:0 16px 0 42px;outline:none;box-shadow:0 10px 30px rgba(0,0,0,.22);transition:border-color .15s,box-shadow .15s}
.search input::placeholder{color:var(--faint)}
.search input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16),0 10px 30px rgba(0,0,0,.28)}
.card{padding:12px 14px;border:1px solid var(--border);border-radius:var(--radius);background:linear-gradient(180deg,var(--surface-2),var(--surface));box-shadow:var(--shadow)}
.hint{display:flex;align-items:center;gap:8px;flex-wrap:wrap;color:var(--muted);font-size:12.5px;margin:0 0 16px}
.chip{display:inline-flex;align-items:center;gap:6px;padding:5px 10px;border-radius:999px;background:var(--surface-2);border:1px solid var(--border);color:var(--text);font-size:11.5px;font-weight:600}
.empty{display:flex;flex-direction:column;align-items:center;gap:10px;padding:54px 20px;text-align:center;color:var(--muted);font-size:13.5px}
.empty-icon{width:44px;height:44px;border-radius:14px;display:grid;place-items:center;background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);color:var(--accent-text)}
.empty-icon svg{width:20px;height:20px}
[hidden]{display:none !important}
:where(a,button,input,select,textarea,summary,[tabindex]):focus-visible{outline:2px solid var(--accent-text) !important;outline-offset:2px}
@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation-duration:.01ms !important;animation-iteration-count:1 !important;transition-duration:.01ms !important;scroll-behavior:auto !important}}
"#;

fn page_start_with_css(
    title: &str,
    extra_css: &str,
    theme_css_text: &str,
    dark: bool,
    lang_code: &str,
) -> String {
    let mut out = String::with_capacity(4096 + extra_css.len());
    out.push_str("<!doctype html><html lang=\"");
    out.push_str(lang_code);
    out.push_str("\"><head><meta charset=\"utf-8\">");
    out.push_str(if dark {
        "<meta name=\"color-scheme\" content=\"dark\">"
    } else {
        "<meta name=\"color-scheme\" content=\"light\">"
    });
    out.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    out.push_str("<title>");
    out.push_str(title);
    out.push_str("</title><style>");
    out.push_str(BASE_CSS);
    out.push_str("</style><style id=\"jupiter-theme\">");
    out.push_str(theme_css_text);
    out.push_str("</style><style>");
    out.push_str(extra_css);
    out.push_str("</style></head>");
    out
}

/// Abre el documento con estilos base, tokens del tema indicado y CSS de la página.
pub fn page_start(title: &str, extra_css: &str, accent_id: &str, bg_id: &str) -> String {
    page_start_with_css(title, extra_css, &theme_css(accent_id, bg_id), true, "es")
}

/// Abre el documento con el acento, fondo, preset y `theme.conf` de la configuración indicada.
pub fn page_start_config(title: &str, extra_css: &str, cfg: &Config) -> String {
    let theme = resolve_theme(cfg);
    let lang = cfg.lang();
    page_start_with_css(
        title,
        extra_css,
        &render_theme_css(&theme),
        theme.dark,
        lang.code,
    )
}

fn escape_brand_tag(tag: &str) -> String {
    let mut out = String::with_capacity(tag.len());
    for ch in tag.chars() {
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

/// Marca pequeña de la esquina superior en páginas internas, con la etiqueta de motor
/// indicada (`Rust · CEF`, `Servo`, `WebView2`…).
pub fn brand(tag: &str) -> String {
    format!(
        "<div class=\"brand\"><span class=\"orb\"></span>Jupiter<span class=\"tag\">{}</span></div>",
        escape_brand_tag(tag)
    )
}

/// Icono SVG de lupa para las cajas de búsqueda.
pub fn search_icon() -> &'static str {
    "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"><circle cx=\"11\" cy=\"11\" r=\"6.5\"/><path d=\"m20 20-3.6-3.6\"/></svg>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_backgrounds_have_unique_ids_and_fallbacks() {
        for (i, a) in ACCENTS.iter().enumerate() {
            assert!(ACCENTS.iter().take(i).all(|prev| prev.id != a.id));
            assert_eq!(accent_by_id(a.id).id, a.id);
        }
        for (i, b) in BACKGROUNDS.iter().enumerate() {
            assert!(BACKGROUNDS.iter().take(i).all(|prev| prev.id != b.id));
            assert_eq!(background_by_id(b.id).id, b.id);
        }
        assert_eq!(accent_by_id("no-existe").id, DEFAULT_ACCENT);
        assert_eq!(background_by_id("no-existe").id, DEFAULT_BG);
        assert_eq!(accent_by_id("violet").u32_text, 0xFFD6_D0FF);
    }

    #[test]
    fn theme_conf_overrides_colors_and_derives_tints() {
        let mut cfg = Config::default();
        let empty = parse_theme_override(
            "# comentario\naccent=#FF7A1A\nnada=1\naccent_2=no-es-color\nbg=#10101\n",
        );
        assert_eq!(empty.accent.as_deref(), Some("#ff7a1a"));
        assert!(empty.accent_2.is_none());
        assert!(empty.bg.is_none());
        assert!(!empty.is_empty());
        assert!(parse_theme_override("# solo comentario\n").is_empty());

        cfg.theme_override = parse_theme_override("accent=#ff7a1a\n");
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#ff7a1a"));
        assert!(css.contains("--accent-rgb:255,122,26"));
        assert!(!css.contains("--accent-2:#9fb8ff"));
        assert!(!css.contains("--accent-text:#d6d0ff"));
        let (rgb, argb) = ui_accent(&cfg);
        assert_ne!(rgb, accent_by_id("violet").rgb);
        assert_eq!(argb & 0xFF, rgb[2] as u32);
        let expected_text = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        assert!(css.contains(&format!("--accent-text:{expected_text}")));
        let html = page_start_config("Prueba", ".x{}", &cfg);
        assert!(html.contains("--accent:#ff7a1a"));

        cfg.theme_override =
            parse_theme_override("accent_2=#00ff00\nbg=#0a0a0a\naccent_text=#abcdef\n");
        let css = theme_css_for(&cfg);
        assert!(css.contains("--bg:#0a0a0a"));
        assert!(css.contains("--accent-2:#00ff00"));
        assert!(css.contains("--accent-text:#abcdef"));
        assert!(css.contains("--bg-glow-1:rgba(124,108,255,.18)"));
        assert!(css.contains("--bg-glow-2:rgba(0,255,0,.10)"));
        assert_eq!(ui_accent(&cfg), ([0xab, 0xcd, 0xef], 0xFFAB_CDEF));
    }

    #[test]
    fn base_page_css_includes_focus_visible_and_reduced_motion() {
        let html = page_start("Prueba", ".x{color:var(--accent)}", "violet", "aurora");
        assert!(html.contains(":focus-visible{outline:2px solid var(--accent-text) !important;outline-offset:2px}"));
        assert!(html.contains("@media (prefers-reduced-motion: reduce)"));
        assert!(html.contains("animation-duration:.01ms !important"));
        assert!(html.contains("scroll-behavior:auto !important"));
        assert!(html.contains("<html lang=\"es\">"));
        assert!(html.contains("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">"));
    }

    #[test]
    fn theme_css_overrides_tokens_for_config() {
        let cfg = Config {
            accent: "rose".to_string(),
            page_theme: "ocean".to_string(),
            ..Config::default()
        };
        let css = theme_css(&cfg.accent, &cfg.page_theme);
        assert!(css.contains("--accent:#e65c8e"));
        assert!(css.contains("--accent-rgb:230,92,142"));
        assert!(css.contains("--accent-text:#ffd0e0"));
        assert!(css.contains("--bg:#06111a"));
        assert!(css.contains("--bg-glow-1:rgba(30,150,220,.20)"));
        let html = page_start_config("Prueba", ".x{color:var(--accent)}", &cfg);
        assert!(html.contains("<style id=\"jupiter-theme\">"));
        assert!(html.contains("--accent:#e65c8e"));
        assert!(html.contains(".x{color:var(--accent)}"));
        assert!(!html.contains("--accent:#7c6cff;</style>"));
    }

    #[test]
    fn black_background_disables_glows() {
        let css = theme_css("violet", "black");
        assert!(css.contains("--bg:#050608"));
        assert!(css.contains("--bg-glow-1:transparent"));
        assert!(css.contains("--bg-glow-2:transparent"));
    }

    #[test]
    fn explicit_page_start_and_brand_tag_are_parametric() {
        let html = page_start("Prueba", ".x{color:var(--accent)}", "amber", "sunset");
        assert!(html.contains("--accent:#e8962a"));
        assert!(html.contains("--bg:#17100e"));
        assert!(html.contains(".x{color:var(--accent)}"));

        let cef = brand("Rust · CEF");
        assert!(cef.contains("<span class=\"tag\">Rust · CEF</span>"));
        let servo = brand("Servo & <CEF>");
        assert!(servo.contains("Servo &amp; &lt;CEF&gt;"));
        assert!(!servo.contains("Rust · CEF"));
    }

    #[test]
    fn embedded_presets_are_valid_unique_and_varied() {
        let list = presets();
        assert!(list.len() >= 8, "se esperaban al menos 8 presets embebidos");
        for (i, preset) in list.iter().enumerate() {
            assert!(
                list.iter().take(i).all(|prev| prev.id != preset.id),
                "id duplicado {}",
                preset.id
            );
            assert_eq!(
                preset_by_id(&preset.id).map(|p| p.id.as_str()),
                Some(preset.id.as_str())
            );
            assert!(!preset.name.trim().is_empty());
            assert!(!preset.description.trim().is_empty());
            for color in [
                &preset.accent,
                &preset.accent_2,
                &preset.accent_text,
                &preset.bg,
            ] {
                let (norm, _, _) = parse_hex_color(color).expect("color #RRGGBB válido");
                assert_eq!(&norm, color);
            }
        }
        assert!(list.iter().any(|preset| preset.dark));
        assert!(list.iter().any(|preset| !preset.dark));
        for expected in [
            "obsidiana",
            "noche-oled",
            "tierra",
            "oceano",
            "bosque",
            "rosa-cuarzo",
            "ambar-nocturno",
            "pergamino",
            "azul-hielo",
            "solarizado",
        ] {
            assert!(preset_by_id(expected).is_some(), "falta preset {expected}");
        }
        assert!(preset_by_id("").is_none());
        assert!(preset_by_id("no-existe").is_none());
        assert_eq!(normalize_preset_id(" Bosque "), Some("bosque".to_string()));
        assert_eq!(normalize_preset_id(""), Some(String::new()));
        assert_eq!(normalize_preset_id("ninguno"), Some(String::new()));
        assert_eq!(normalize_preset_id("no-existe"), None);
    }

    #[test]
    fn preset_json_validation_rejects_duplicates_invalid_hex_and_ids() {
        let valid = r##"{"presets":[{"id":"uno","name":"Uno","accent":"#112233","accent_2":"#445566","accent_text":"#ddeeff","bg":"#010203"}]}"##;
        let parsed = parse_theme_presets(valid).unwrap();
        assert_eq!(parsed.len(), 1);
        assert!(parsed[0].dark);
        assert!(parsed[0].description.is_empty());

        let dup = r##"{"presets":[
            {"id":"uno","name":"Uno","accent":"#112233","accent_2":"#445566","accent_text":"#ddeeff","bg":"#010203"},
            {"id":"uno","name":"Dos","accent":"#112233","accent_2":"#445566","accent_text":"#ddeeff","bg":"#010203"}
        ]}"##;
        assert!(parse_theme_presets(dup).unwrap_err().contains("duplicado"));

        let bad_hex = r##"{"presets":[{"id":"uno","name":"Uno","accent":"#12345","accent_2":"#445566","accent_text":"#ddeeff","bg":"#010203"}]}"##;
        assert!(parse_theme_presets(bad_hex).unwrap_err().contains("accent"));

        let bad_id = r##"{"presets":[{"id":"Mal Id","name":"Uno","accent":"#112233","accent_2":"#445566","accent_text":"#ddeeff","bg":"#010203"}]}"##;
        assert!(parse_theme_presets(bad_id).unwrap_err().contains("id inválido"));

        assert!(parse_theme_presets("{nope").is_err());
        assert!(parse_theme_presets(r#"{"presets":[]}"#).is_err());
    }

    #[test]
    fn preset_changes_theme_and_theme_conf_overrides_it() {
        let mut cfg = Config::default();
        let base_css = theme_css_for(&cfg);
        assert!(base_css.contains("--accent:#7c6cff"));
        assert!(base_css.contains("--bg:#0b0d12"));

        cfg.accent = "rose".to_string();
        cfg.page_theme = "ocean".to_string();
        cfg.theme_preset = "bosque".to_string();
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#4caf7d"));
        assert!(css.contains("--accent-2:#8bdaa9"));
        assert!(css.contains("--accent-text:#d3f5e0"));
        assert!(css.contains("--bg:#0c1712"));
        assert!(css.contains("color-scheme:dark"));
        assert_eq!(ui_accent(&cfg), ([0xd3, 0xf5, 0xe0], 0xFFD3_F5E0));
        let html = page_start_config("Prueba", ".x{}", &cfg);
        assert!(html.contains("--accent:#4caf7d"));
        assert!(html.contains("--bg:#0c1712"));

        cfg.theme_override = parse_theme_override("bg=#101010\n");
        let css = theme_css_for(&cfg);
        assert!(css.contains("--bg:#101010"));
        assert!(css.contains("--accent:#4caf7d"));
        assert!(css.contains("--accent-text:#d3f5e0"));
        assert_eq!(ui_accent(&cfg), ([0xd3, 0xf5, 0xe0], 0xFFD3_F5E0));

        cfg.theme_override = parse_theme_override("accent=#ff7a1a\n");
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#ff7a1a"));
        assert!(!css.contains("--accent:#4caf7d"));
        assert!(!css.contains("--accent-2:#8bdaa9"));
        assert!(!css.contains("--accent-text:#d3f5e0"));
        assert!(css.contains("--bg:#0c1712"));

        cfg.theme_override = parse_theme_override("accent_text=#abcdef\n");
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#4caf7d"));
        assert!(css.contains("--accent-text:#abcdef"));
        assert_eq!(ui_accent(&cfg), ([0xab, 0xcd, 0xef], 0xFFAB_CDEF));

        cfg.theme_override = ThemeOverride::default();
        cfg.theme_preset = "no-existe".to_string();
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#e65c8e"));
        assert!(css.contains("--bg:#06111a"));
        cfg.theme_preset.clear();
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#e65c8e"));
        assert!(css.contains("--bg:#06111a"));
    }

    #[test]
    fn light_preset_emits_light_scheme_tokens_and_meta() {
        let cfg = Config {
            theme_preset: "pergamino".to_string(),
            ..Config::default()
        };
        let css = theme_css_for(&cfg);
        assert!(css.contains("--accent:#9c3d1c"));
        assert!(css.contains("--bg:#f4efe4"));
        assert!(css.contains("color-scheme:light"));
        assert!(css.contains("--accent-contrast:#ffffff"));
        assert!(css.contains("--surface:"));
        assert!(css.contains("--text:#232730"));
        let html = page_start_config("Prueba", ".x{}", &cfg);
        assert!(html.contains("<meta name=\"color-scheme\" content=\"light\">"));
        assert!(html.contains("--surface:"));
        assert_eq!(ui_accent(&cfg), ([0x6f, 0x2a, 0x12], 0xFF6F_2A12));
    }
}
