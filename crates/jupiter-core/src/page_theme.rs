//! Tema visual compartido por las páginas internas HTML (nueva pestaña, historial,
//! marcadores, ajustes, Escudos y paleta): tokens, acento, fondos, tarjetas, pills,
//! búsqueda y estados vacíos.
//!
//! Sin servidor ni recursos externos: solo CSS/HTML autocontenido al estilo OpenCode / ytm-rs.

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

/// CSS que sobrescribe los tokens de acento y fondo según la configuración.
pub fn theme_css(accent_id: &str, bg_id: &str) -> String {
    let a = accent_by_id(accent_id);
    let b = background_by_id(bg_id);
    format!(
        ":root{{--accent:{};--accent-2:{};--accent-rgb:{};--accent-2-rgb:{};--accent-text:{};--accent-text-rgb:{};--accent-soft:rgba({},.14);--bg:{};--bg-glow-1:{};--bg-glow-2:{};}}",
        a.accent,
        a.accent_2,
        a.accent_rgb,
        a.accent_2_rgb,
        a.text,
        a.text_rgb,
        a.accent_rgb,
        b.bg,
        b.glow_1,
        b.glow_2
    )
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
h1{margin:0;font-size:34px;line-height:1.08;letter-spacing:-.025em;background:linear-gradient(120deg,#ffffff 20%,var(--accent-text) 62%,var(--accent-2));-webkit-background-clip:text;background-clip:text;color:transparent}
.subtitle{margin:8px 0 0;color:var(--muted);font-size:13.5px}
.search{position:relative;flex:1;min-width:250px;max-width:380px}
.search svg{position:absolute;left:15px;top:50%;transform:translateY(-50%);width:16px;height:16px;color:var(--muted);pointer-events:none}
.search input{width:100%;height:42px;border-radius:13px;border:1px solid var(--border);background:linear-gradient(180deg,rgba(25,29,40,.92),rgba(17,19,27,.92));color:var(--text-strong);font-size:13.5px;padding:0 16px 0 42px;outline:none;box-shadow:0 10px 30px rgba(0,0,0,.22);transition:border-color .15s,box-shadow .15s}
.search input::placeholder{color:var(--faint)}
.search input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16),0 10px 30px rgba(0,0,0,.28)}
.card{padding:12px 14px;border:1px solid var(--border);border-radius:var(--radius);background:linear-gradient(180deg,rgba(25,29,40,.90),rgba(17,19,27,.90));box-shadow:var(--shadow)}
.hint{display:flex;align-items:center;gap:8px;flex-wrap:wrap;color:var(--muted);font-size:12.5px;margin:0 0 16px}
.chip{display:inline-flex;align-items:center;gap:6px;padding:5px 10px;border-radius:999px;background:rgba(255,255,255,.045);border:1px solid var(--border);color:#c9cfdd;font-size:11.5px;font-weight:600}
.empty{display:flex;flex-direction:column;align-items:center;gap:10px;padding:54px 20px;text-align:center;color:var(--muted);font-size:13.5px}
.empty-icon{width:44px;height:44px;border-radius:14px;display:grid;place-items:center;background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);color:var(--accent-text)}
.empty-icon svg{width:20px;height:20px}
[hidden]{display:none !important}
"#;

/// Abre el documento con estilos base, tokens del tema indicado y CSS de la página.
pub fn page_start(title: &str, extra_css: &str, accent_id: &str, bg_id: &str) -> String {
    let mut out = String::with_capacity(4096 + extra_css.len());
    out.push_str("<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">");
    out.push_str("<meta name=\"color-scheme\" content=\"dark\">");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    out.push_str("<title>");
    out.push_str(title);
    out.push_str("</title><style>");
    out.push_str(BASE_CSS);
    out.push_str("</style><style id=\"jupiter-theme\">");
    out.push_str(&theme_css(accent_id, bg_id));
    out.push_str("</style><style>");
    out.push_str(extra_css);
    out.push_str("</style></head>");
    out
}

/// Abre el documento con el acento y fondo de la configuración indicada.
pub fn page_start_config(title: &str, extra_css: &str, cfg: &Config) -> String {
    page_start(title, extra_css, &cfg.accent, &cfg.page_theme)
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
    fn theme_css_overrides_tokens_for_config() {
        let mut cfg = Config::default();
        cfg.accent = "rose".to_string();
        cfg.page_theme = "ocean".to_string();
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
}
