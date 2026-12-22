//! Internacionalización (i18n) de Jupiter Rust, sin dependencias externas.
//!
//! Los catálogos viven en `crates/jupiter-core/locales/<código>.txt` con líneas
//! `clave=texto` (los `#` son comentarios; `\n` se expande a salto de línea) y se
//! embeben en el binario. Añadir un idioma nuevo consiste en crear su archivo y
//! registrarlo en [`LANGUAGES`]; el mapeo de variantes (`es-419`, `en_GB`, `ru-RU`,
//! `es_ES.UTF-8`…) es automático por prefijo de idioma.
//!
//! Si a un idioma le falta una clave se cae en cascada a inglés y luego a español;
//! si no está en ninguno se devuelve la propia clave (visible en tests y depuración).

use std::collections::{BTreeSet, HashMap};
use std::sync::{OnceLock, RwLock};

/// Un idioma soportado por la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lang {
    /// Código ISO 639-1 en minúsculas (`es`, `en`, `ru`).
    pub code: &'static str,
    /// Nombre del idioma en su propia lengua (para el selector de Ajustes).
    pub native_name: &'static str,
    /// Catálogo `clave=texto` embebido.
    catalog: &'static str,
}

/// Idiomas disponibles. Para añadir uno: crea `locales/<código>.txt` y añade aquí su
/// entrada con `include_str!`; el resto (detección, selector, tests de paridad) sale solo.
pub const LANGUAGES: &[Lang] = &[
    Lang {
        code: "es",
        native_name: "Español",
        catalog: include_str!("../locales/es.txt"),
    },
    Lang {
        code: "en",
        native_name: "English",
        catalog: include_str!("../locales/en.txt"),
    },
    Lang {
        code: "ru",
        native_name: "Русский",
        catalog: include_str!("../locales/ru.txt"),
    },
];

/// Código del idioma base del proyecto.
pub const DEFAULT_CODE: &str = "es";
/// Código al que se cae si falta una traducción.
pub const FALLBACK_CODE: &str = "en";

/// Idioma español (base).
pub fn spanish() -> Lang {
    by_code(DEFAULT_CODE).unwrap_or(LANGUAGES[0])
}

/// Idioma inglés (fallback internacional).
pub fn english() -> Lang {
    by_code(FALLBACK_CODE).unwrap_or(LANGUAGES[0])
}

/// Busca un idioma por código exacto (`es`, `en`, `ru`, sin distinguir mayúsculas).
pub fn by_code(code: &str) -> Option<Lang> {
    let code = code.trim().to_ascii_lowercase();
    LANGUAGES.iter().copied().find(|l| l.code == code)
}

/// Extrae el prefijo de idioma de un locale del sistema (`es_419.UTF-8` → `es`).
fn locale_prefix(locale: &str) -> String {
    let first = locale.trim().split([':', ';']).next().unwrap_or("");
    let base = first
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-")
        .to_ascii_lowercase();
    base.split('-').next().unwrap_or("").to_string()
}

/// Mapea un locale o variante (`es-ES`, `es_419.UTF-8`, `en-GB`, `ru-RU`, `es:en`) al
/// idioma base soportado. Devuelve `None` para locales neutros (`C`, `POSIX`) o no
/// soportados.
pub fn match_locale(locale: &str) -> Option<Lang> {
    let prefix = locale_prefix(locale);
    if prefix.is_empty() {
        return None;
    }
    // Alias históricos ISO 639-1 que aún aparecen en algunos sistemas.
    let code = match prefix.as_str() {
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        other => other,
    };
    by_code(code)
}

/// Normaliza el valor de `language` de `config.txt`: `auto` o un código/variante soportado.
/// Devuelve `None` si no es válido (se ignora y se conserva el valor actual).
pub fn normalize_preference(value: &str) -> Option<String> {
    let v = value.trim().to_ascii_lowercase();
    if v.is_empty() || v == "auto" {
        return Some("auto".to_string());
    }
    match_locale(&v).map(|l| l.code.to_string())
}

/// `true` si el locale es neutro (`C`, `POSIX`, `C.UTF-8`), típico de entornos sin
/// idioma configurado.
fn is_neutral_locale(locale: &str) -> bool {
    let prefix = locale_prefix(locale);
    prefix.is_empty() || prefix == "c" || prefix == "posix"
}

/// Resuelve el idioma efectivo a partir de la preferencia (`auto`, `es`, `en`, `ru`…) y
/// el locale del sistema. Con `auto`: si el sistema usa un idioma soportado o una de sus
/// variantes (`es-419`, `en_US.UTF-8`, `ru-KZ`…) se usa ese; si el locale es neutro o no
/// hay información se queda el idioma base (`es`); si es un idioma no soportado se usa
/// inglés como idioma internacional.
pub fn resolve(preference: &str, system_locale: &str) -> Lang {
    let pref = preference.trim();
    if !pref.is_empty() && !pref.eq_ignore_ascii_case("auto") {
        if let Some(lang) = match_locale(pref) {
            return lang;
        }
    }
    if let Some(lang) = match_locale(system_locale) {
        return lang;
    }
    if is_neutral_locale(system_locale) {
        spanish()
    } else {
        english()
    }
}

/// Locale del sistema operativo: `GetUserDefaultLocaleName` en Windows (p. ej.
/// `es-CO`, `en-US`, `ru-RU`) y `LC_ALL`/`LC_MESSAGES`/`LANG` en Linux/macOS
/// (p. ej. `es_ES.UTF-8`). Devuelve cadena vacía si no se puede determinar.
pub fn system_locale() -> String {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
        }
        let mut buf = [0u16; 85];
        let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 {
            let end = (len as usize).saturating_sub(1);
            return String::from_utf16_lossy(&buf[..end]);
        }
        String::new()
    }
    #[cfg(not(target_os = "windows"))]
    {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(var) {
                let value = value.trim();
                if !value.is_empty() {
                    return value.to_string();
                }
            }
        }
        String::new()
    }
}

fn parse_catalog(source: &'static str) -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    for raw in source.lines() {
        let line = raw.trim_end_matches('\r').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() || value.is_empty() {
            continue;
        }
        // `\n` literal del catálogo se convierte en salto de línea real. Se filtra para
        // no asignar memoria en cada llamada: las claves con salto de línea son raras y
        // se guardan ya expandidas en un mapa aparte si hiciera falta. Como `source` es
        // estático, usamos `Box::leak` solo para los valores con `\n` (una vez por arranque).
        let expanded: &'static str = if value.contains("\\n") {
            Box::leak(value.replace("\\n", "\n").into_boxed_str())
        } else {
            value
        };
        map.insert(key, expanded);
    }
    map
}

type CatalogMap = HashMap<&'static str, HashMap<&'static str, &'static str>>;

fn catalogs() -> &'static CatalogMap {
    static CATALOGS: OnceLock<CatalogMap> = OnceLock::new();
    CATALOGS.get_or_init(|| {
        LANGUAGES
            .iter()
            .map(|lang| (lang.code, parse_catalog(lang.catalog)))
            .collect()
    })
}

/// Busca una clave con cascada: idioma pedido → inglés → español. Devuelve `None` si no
/// existe en ningún catálogo.
pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    let all = catalogs();
    if let Some(value) = all.get(lang.code).and_then(|m| m.get(key)) {
        return Some(*value);
    }
    for code in [FALLBACK_CODE, DEFAULT_CODE] {
        if code != lang.code {
            if let Some(value) = all.get(code).and_then(|m| m.get(key)) {
                return Some(*value);
            }
        }
    }
    None
}

/// Traduce `key` al idioma indicado. Si falta en todos los catálogos devuelve la clave
/// tal cual (para detectar claves sin traducir en tests).
pub fn t<'a>(lang: Lang, key: &'a str) -> &'a str {
    lookup(lang, key).unwrap_or(key)
}

/// Como [`t`] pero interpola argumentos posicionales `{0}`, `{1}`… en el texto.
pub fn tf(lang: Lang, key: &str, args: &[&str]) -> String {
    let mut out = t(lang, key).to_string();
    for (index, arg) in args.iter().enumerate() {
        out = out.replace(&format!("{{{index}}}"), arg);
    }
    out
}

static ACTIVE: RwLock<Option<Lang>> = RwLock::new(None);

/// Fija el idioma activo para el código que no tiene acceso directo a `Config`
/// (p. ej. la barra nativa y el menú contextual del binario CEF).
pub fn set_active(lang: Lang) {
    if let Ok(mut guard) = ACTIVE.write() {
        *guard = Some(lang);
    }
}

/// Idioma activo. Si nadie llamó a [`set_active`] todavía, resuelve con el locale del
/// sistema (mismo comportamiento que `language=auto`).
pub fn active() -> Lang {
    if let Ok(guard) = ACTIVE.read() {
        if let Some(lang) = *guard {
            return lang;
        }
    }
    resolve("auto", &system_locale())
}

/// Traduce una clave al idioma activo.
pub fn ta<'a>(key: &'a str) -> &'a str {
    t(active(), key)
}

/// Como [`ta`] con interpolación posicional.
pub fn tfa(key: &str, args: &[&str]) -> String {
    tf(active(), key, args)
}

/// Escapa una cadena como literal JavaScript entre comillas dobles (también escapa `<`,
/// `>` y `&` como `\uXXXX` para que el texto no pueda cerrar un `<script>`).
pub fn js_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Genera un `<script>` que define `window.__JUPITER_I18N` con las claves indicadas
/// (clave de catálogo = propiedad JS) traducidas al idioma activo. Así las páginas con
/// JavaScript propio (Nueva pestaña, Paleta…) reciben sus textos sin duplicar literales.
pub fn js_bundle(lang: Lang, keys: &[&str]) -> String {
    let mut out = String::from("<script>window.__JUPITER_I18N={");
    for (index, key) in keys.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&js_string(key));
        out.push(':');
        out.push_str(&js_string(t(lang, key)));
    }
    out.push_str("};</script>");
    out
}

/// Claves de un catálogo (para tests de paridad y herramientas de contribución).
pub fn catalog_keys(code: &str) -> BTreeSet<&'static str> {
    catalogs()
        .get(code)
        .map(|map| map.keys().copied().collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if let Some(close) = text[i + 1..].find('}') {
                    let inner = &text[i + 1..i + 1 + close];
                    if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit()) {
                        out.insert(inner.to_string());
                        i += close + 2;
                        continue;
                    }
                }
            }
            i += 1;
        }
        out
    }

    #[test]
    fn catalogs_share_the_same_keys_and_placeholders() {
        assert!(LANGUAGES.len() >= 3);
        let base = catalog_keys(DEFAULT_CODE);
        assert!(base.len() > 40, "catálogo base demasiado pequeño: {}", base.len());
        for lang in LANGUAGES {
            let keys = catalog_keys(lang.code);
            let missing: Vec<_> = base.difference(&keys).copied().collect();
            let extra: Vec<_> = keys.difference(&base).copied().collect();
            assert!(missing.is_empty(), "{}: faltan claves {:?}", lang.code, missing);
            assert!(extra.is_empty(), "{}: sobran claves {:?}", lang.code, extra);
            for key in &base {
                let es = lookup(spanish(), key).expect(key);
                let value = lookup(*lang, key).expect(key);
                assert!(!value.trim().is_empty(), "{}: {key} vacía", lang.code);
                assert_eq!(
                    placeholders(es),
                    placeholders(value),
                    "{}: placeholders distintos en {key}",
                    lang.code
                );
            }
        }
    }

    #[test]
    fn maps_locale_variants_to_base_language() {
        assert_eq!(match_locale("es"), Some(spanish()));
        assert_eq!(match_locale("es-ES"), Some(spanish()));
        assert_eq!(match_locale("es_419"), Some(spanish()));
        assert_eq!(match_locale("es_AR.UTF-8"), Some(spanish()));
        assert_eq!(match_locale("en-US"), Some(english()));
        assert_eq!(match_locale("en_GB.UTF-8"), Some(english()));
        assert_eq!(match_locale("ru-RU"), Some(by_code("ru").unwrap()));
        assert_eq!(match_locale("ru_RU.UTF-8"), Some(by_code("ru").unwrap()));
        assert_eq!(match_locale("fr-FR"), None);
        assert_eq!(match_locale("C"), None);
        assert_eq!(match_locale("POSIX"), None);
    }

    #[test]
    fn resolve_prefers_explicit_language_and_auto_detects_variants() {
        let ru = by_code("ru").unwrap();
        assert_eq!(resolve("en", "es-ES"), english());
        assert_eq!(resolve("ru", "en-US"), ru);
        assert_eq!(resolve("auto", "es_419"), spanish());
        assert_eq!(resolve("auto", "en_US.UTF-8"), english());
        assert_eq!(resolve("auto", "ru-KZ"), ru);
        assert_eq!(resolve("", "ru-RU"), ru);
        // Idioma del sistema no soportado: inglés como idioma internacional.
        assert_eq!(resolve("auto", "fr-FR"), english());
        // Entorno sin locale: se queda el idioma base del proyecto.
        assert_eq!(resolve("auto", ""), spanish());
        assert_eq!(resolve("auto", "C.UTF-8"), spanish());
        assert_eq!(resolve("auto", "POSIX"), spanish());
    }

    #[test]
    fn normalize_preference_accepts_auto_variants_and_rejects_junk() {
        assert_eq!(normalize_preference("auto").as_deref(), Some("auto"));
        assert_eq!(normalize_preference("").as_deref(), Some("auto"));
        assert_eq!(normalize_preference("en-US").as_deref(), Some("en"));
        assert_eq!(normalize_preference("ES_es").as_deref(), Some("es"));
        assert_eq!(normalize_preference("ru-RU").as_deref(), Some("ru"));
        assert_eq!(normalize_preference("klingon"), None);
    }

    #[test]
    fn translate_falls_back_and_interpolates() {
        let en = english();
        assert_eq!(ta("nav.tab_new"), t(active(), "nav.tab_new"));
        assert_eq!(t(en, "nav.settings"), "Settings (Ctrl+,)");
        assert_eq!(
            tf(en, "nav.shields_label", &["3"]),
            "Shields · 3"
        );
        assert_eq!(t(en, "clave.que.no.existe"), "clave.que.no.existe");
        // Interpolación con varios argumentos.
        assert!(tf(en, "nav.memory_name_n", &["2", "148"]).contains("2"));
        assert!(tf(en, "nav.memory_name_n", &["2", "148"]).contains("148"));
    }

    #[test]
    fn js_bundle_escapes_and_translates() {
        assert_eq!(js_string("a\"b\\c</script>"), "\"a\\\"b\\\\c\\u003c/script\\u003e\"");
        let bundle = js_bundle(english(), &["newtab.title", "nav.shields_label"]);
        assert!(bundle.starts_with("<script>window.__JUPITER_I18N={"));
        assert!(bundle.contains("\"newtab.title\":\"New tab\""));
        assert!(bundle.contains("\"nav.shields_label\":\"Shields · {0}\""));
        assert!(bundle.ends_with("};</script>"));
    }
}
