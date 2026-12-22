//! Bóveda local de contraseñas cifrada y página interna (`Ctrl+K → Contraseñas`).
//!
//! - En disco: `<data_dir>/vault.bin` con cabecera `JUPV1` + iteraciones (u32 LE) + salt (16 B)
//!   + nonce (12 B) + texto cifrado con AES-256-GCM. La clave de 32 B se deriva de la contraseña
//!     maestra con PBKDF2-HMAC-SHA256 (210 000 iteraciones); la contraseña maestra no se guarda y
//!     la clave solo vive en memoria mientras la bóveda está desbloqueada (se borra al bloquear o
//!     cerrar Jupiter).
//! - Importación: CSV exportado de Chrome/Edge (`name,url,username,password,note`) o Firefox
//!   (`url,username,password,...`), con parser RFC 4180 (comillas, comas y saltos dentro de comillas).
//! - Página interna: crear/desbloquear la bóveda, añadir/eliminar entradas, mostrar/copiar
//!   contraseñas e importar CSV. Sin red: todas las acciones son URLs `jupiter.invalid`.

use std::num::NonZeroU32;
use std::sync::{Mutex, OnceLock};

use base64::Engine;
use ring::aead::{self, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};

use crate::config::{self, Config};

/// Título de la página interna.
pub const TITLE: &str = "Contraseñas";
/// URL interna de la página de contraseñas (los formularios añaden `?acción=...`).
pub const ACTION_BASE: &str = "https://jupiter.invalid/passwords";
/// Prefijo de las URLs de acción de la página de contraseñas.
pub const ACTION_PREFIX: &str = "https://jupiter.invalid/passwords?";
/// URL interna que abre el diálogo nativo para importar un CSV de contraseñas.
pub const IMPORT_URL: &str = "https://jupiter.invalid/passwords/import";
/// Prefijo del mensaje de consola con el que el script inyectado avisa de un login enviado
/// (`__JUPITER_PW_SAVE__<usuario urlencoded>|<contraseña urlencoded>`).
pub const PASSWORD_SAVE_PREFIX: &str = "__JUPITER_PW_SAVE__";

const MAX_ENTRIES: usize = 2000;
const MAX_IMPORT_BYTES: u64 = 8 * 1024 * 1024;
const MIN_MASTER_CHARS: usize = 8;
const DEFAULT_ITERATIONS: u32 = 210_000;
const MIN_ITERATIONS: u32 = 10_000;
const MAX_ITERATIONS: u32 = 2_000_000;

const MAGIC: &[u8; 5] = b"JUPV1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;
const TAG_LEN: usize = 16;
const HEADER_LEN: usize = MAGIC.len() + 4 + SALT_LEN + NONCE_LEN;

/// Estado de la bóveda para pintar la página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultStatus {
    Missing,
    Locked,
    Unlocked(usize),
}

/// Una credencial guardada (el sitio es el host normalizado, p. ej. `example.com`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub site: String,
    pub username: String,
    pub password: String,
    pub note: String,
}

// ---------------------------------------------------------------------------
// Criptografía (ring): PBKDF2-HMAC-SHA256 + AES-256-GCM
// ---------------------------------------------------------------------------

fn random_bytes<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0u8; N];
    SystemRandom::new()
        .fill(&mut out)
        .map_err(|_| "no se pudo generar aleatoriedad segura".to_string())?;
    Ok(out)
}

fn derive_key(master: &str, salt: &[u8], iterations: u32) -> Result<[u8; KEY_LEN], String> {
    let iter = NonZeroU32::new(iterations).ok_or("iteraciones inválidas")?;
    let mut key = [0u8; KEY_LEN];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iter,
        salt,
        master.as_bytes(),
        &mut key,
    );
    Ok(key)
}

fn seal(
    key: &[u8; KEY_LEN],
    salt: &[u8; SALT_LEN],
    iterations: u32,
    nonce: &[u8; NONCE_LEN],
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let unbound =
        UnboundKey::new(&aead::AES_256_GCM, key).map_err(|_| "clave inválida".to_string())?;
    let sealing = LessSafeKey::new(unbound);
    let mut in_out = plaintext.to_vec();
    sealing
        .seal_in_place_append_tag(Nonce::assume_unique_for_key(*nonce), Aad::empty(), &mut in_out)
        .map_err(|_| "no se pudo cifrar la bóveda".to_string())?;
    let mut out = Vec::with_capacity(HEADER_LEN + in_out.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&iterations.to_le_bytes());
    out.extend_from_slice(salt);
    out.extend_from_slice(nonce);
    out.extend_from_slice(&in_out);
    Ok(out)
}

struct VaultHeader {
    iterations: u32,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
}

fn parse_header(bytes: &[u8]) -> Option<VaultHeader> {
    if bytes.len() < HEADER_LEN + TAG_LEN || &bytes[..MAGIC.len()] != MAGIC {
        return None;
    }
    let iterations = u32::from_le_bytes(bytes[5..9].try_into().ok()?);
    let salt: [u8; SALT_LEN] = bytes[9..9 + SALT_LEN].try_into().ok()?;
    let nonce: [u8; NONCE_LEN] = bytes[9 + SALT_LEN..HEADER_LEN].try_into().ok()?;
    Some(VaultHeader {
        iterations,
        salt,
        nonce,
    })
}

fn open_with_key(key: &[u8; KEY_LEN], bytes: &[u8], header: &VaultHeader) -> Result<Vec<u8>, String> {
    let unbound =
        UnboundKey::new(&aead::AES_256_GCM, key).map_err(|_| "clave inválida".to_string())?;
    let opening = LessSafeKey::new(unbound);
    let mut in_out = bytes[HEADER_LEN..].to_vec();
    let plain = opening
        .open_in_place(
            Nonce::assume_unique_for_key(header.nonce),
            Aad::empty(),
            &mut in_out,
        )
        .map_err(|_| "no se pudo descifrar la bóveda".to_string())?;
    Ok(plain.to_vec())
}

/// Cifra con sal y nonce explícitos (para pruebas); en producción se usan aleatorios.
#[cfg(test)]
fn encrypt_with(
    master: &str,
    plaintext: &str,
    iterations: u32,
    salt: &[u8; SALT_LEN],
    nonce: &[u8; NONCE_LEN],
) -> Result<Vec<u8>, String> {
    let key = derive_key(master, salt, iterations)?;
    seal(&key, salt, iterations, nonce, plaintext.as_bytes())
}

/// Descifra un `vault.bin` con la contraseña maestra (función pura para pruebas).
#[cfg(test)]
fn decrypt_with(master: &str, bytes: &[u8]) -> Result<String, String> {
    let header = parse_header(bytes).ok_or_else(|| "archivo de bóveda no válido".to_string())?;
    if header.iterations < MIN_ITERATIONS || header.iterations > MAX_ITERATIONS {
        return Err("cabecera de bóveda no válida".to_string());
    }
    let key = derive_key(master, &header.salt, header.iterations)?;
    let plain = open_with_key(&key, bytes, &header)?;
    String::from_utf8(plain).map_err(|_| "el contenido de la bóveda no es UTF-8".to_string())
}

fn seal_fresh(
    key: &[u8; KEY_LEN],
    salt: &[u8; SALT_LEN],
    iterations: u32,
    plaintext: &[u8],
) -> Result<Vec<u8>, String> {
    let nonce: [u8; NONCE_LEN] = random_bytes()?;
    seal(key, salt, iterations, &nonce, plaintext)
}

// ---------------------------------------------------------------------------
// Serialización de credenciales (campos en base64 separados por tabulador)
// ---------------------------------------------------------------------------

fn encode_field(value: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(value.as_bytes())
}

fn decode_field(value: &str) -> String {
    base64::engine::general_purpose::STANDARD
        .decode(value.trim())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

/// Serializa credenciales a texto plano (luego se cifra): una por línea, campos base64.
pub fn serialize_credentials(entries: &[Credential]) -> String {
    let mut out = String::new();
    for entry in entries {
        out.push_str(&encode_field(&entry.site));
        out.push('\t');
        out.push_str(&encode_field(&entry.username));
        out.push('\t');
        out.push_str(&encode_field(&entry.password));
        out.push('\t');
        out.push_str(&encode_field(&entry.note));
        out.push('\n');
    }
    out
}

/// Parsea el texto plano de la bóveda (ignora líneas mal formadas o sin sitio).
pub fn parse_credentials(text: &str) -> Vec<Credential> {
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.splitn(4, '\t').collect();
        if parts.len() < 3 {
            continue;
        }
        let site = decode_field(parts[0]);
        if site.is_empty() {
            continue;
        }
        out.push(Credential {
            site,
            username: decode_field(parts[1]),
            password: decode_field(parts[2]),
            note: decode_field(parts.get(3).copied().unwrap_or("")),
        });
        if out.len() >= MAX_ENTRIES {
            break;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Sitios, CSV y fusión
// ---------------------------------------------------------------------------

/// Normaliza una URL o dominio a host en minúsculas sin `www.` (`https://www.Ejemplo.com/x`
/// → `ejemplo.com`). `None` si no parece un sitio web.
pub fn normalize_site(input: &str) -> Option<String> {
    let mut s = input.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Some((_, rest)) = s.split_once("://") {
        s = rest.to_string();
    }
    let authority = s
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('@')
        .next()
        .unwrap_or("");
    let host = authority.split(':').next().unwrap_or("").trim_end_matches('.');
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty()
        || host.contains(char::is_whitespace)
        || (!host.contains('.') && host != "localhost")
    {
        return None;
    }
    Some(host.to_string())
}

/// Parser CSV RFC 4180 (comillas dobles, `""` como comilla literal, comas y saltos dentro de
/// comillas, CRLF/LF, BOM inicial).
fn parse_csv_rows(csv: &str) -> Vec<Vec<String>> {
    let csv = csv.strip_prefix('\u{feff}').unwrap_or(csv);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = csv.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => in_quotes = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                if !row.iter().all(|f| f.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => field.push(ch),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if !row.iter().all(|f| f.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

/// Parsea un CSV de contraseñas de Chrome/Edge/Firefox. Devuelve `(válidas, filas de datos)`.
/// Requiere cabecera con columnas `url`, `username` y `password` (y opcional `note`).
pub fn parse_csv(csv: &str) -> Result<(Vec<Credential>, usize), String> {
    parse_csv_lang(csv, crate::i18n::spanish())
}

/// Como [`parse_csv`] con los mensajes de error en el idioma indicado.
pub fn parse_csv_lang(csv: &str, lang: crate::i18n::Lang) -> Result<(Vec<Credential>, usize), String> {
    let rows = parse_csv_rows(csv);
    let Some(header) = rows.first() else {
        return Err(crate::i18n::t(lang, "passwords.err_csv_empty").to_string());
    };
    let header: Vec<String> = header.iter().map(|h| h.trim().to_lowercase()).collect();
    let col = |name: &str| header.iter().position(|h| h == name);
    let (Some(i_url), Some(i_user), Some(i_pass)) =
        (col("url").or_else(|| col("origin")), col("username"), col("password"))
    else {
        return Err(crate::i18n::t(lang, "passwords.err_csv_header").to_string());
    };
    let i_note = col("note");
    let data_rows = &rows[1..];
    let mut out: Vec<Credential> = Vec::new();
    for row in data_rows {
        let raw_url = row.get(i_url).map(String::as_str).unwrap_or("");
        let Some(site) = normalize_site(raw_url) else {
            continue;
        };
        let username = row.get(i_user).map(|s| s.trim()).unwrap_or("").to_string();
        let password = row.get(i_pass).cloned().unwrap_or_default();
        if password.is_empty() {
            continue;
        }
        let note = i_note
            .and_then(|i| row.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if out
            .iter()
            .any(|c| c.site == site && c.username == username)
        {
            continue;
        }
        out.push(Credential {
            site,
            username,
            password,
            note,
        });
        if out.len() >= MAX_ENTRIES {
            break;
        }
    }
    Ok((out, data_rows.len()))
}

/// Fusiona credenciales importadas sin duplicar `(sitio, usuario)` y respetando el tope.
pub fn merge_credentials(
    existing: &mut Vec<Credential>,
    incoming: &[Credential],
    max: usize,
) -> (usize, usize) {
    let mut added = 0usize;
    let mut skipped = 0usize;
    for credential in incoming {
        if existing
            .iter()
            .any(|c| c.site == credential.site && c.username == credential.username)
        {
            skipped += 1;
            continue;
        }
        if existing.len() >= max {
            skipped += 1;
            continue;
        }
        existing.push(credential.clone());
        added += 1;
    }
    (added, skipped)
}

// ---------------------------------------------------------------------------
// Estado global y persistencia
// ---------------------------------------------------------------------------

struct VaultState {
    unlocked: bool,
    key: [u8; KEY_LEN],
    salt: [u8; SALT_LEN],
    iterations: u32,
    entries: Vec<Credential>,
}

impl Default for VaultState {
    fn default() -> Self {
        Self {
            unlocked: false,
            key: [0u8; KEY_LEN],
            salt: [0u8; SALT_LEN],
            iterations: DEFAULT_ITERATIONS,
            entries: Vec::new(),
        }
    }
}

static VAULT: OnceLock<Mutex<VaultState>> = OnceLock::new();

fn vault_lock() -> &'static Mutex<VaultState> {
    VAULT.get_or_init(|| Mutex::new(VaultState::default()))
}

fn vault_file() -> std::path::PathBuf {
    config::data_dir().join("vault.bin")
}

fn save_state(st: &VaultState) -> Result<(), String> {
    let plain = serialize_credentials(&st.entries);
    let bytes = seal_fresh(&st.key, &st.salt, st.iterations, plain.as_bytes())?;
    let dir = config::data_dir();
    std::fs::create_dir_all(&dir).map_err(|_| "no se pudo crear la carpeta de datos".to_string())?;
    std::fs::write(vault_file(), &bytes).map_err(|_| "no se pudo escribir la bóveda".to_string())
}

/// Estado actual de la bóveda local.
pub fn status() -> VaultStatus {
    let exists = vault_file().is_file();
    let Ok(st) = vault_lock().lock() else {
        return if exists {
            VaultStatus::Locked
        } else {
            VaultStatus::Missing
        };
    };
    if st.unlocked {
        VaultStatus::Unlocked(st.entries.len())
    } else if exists {
        VaultStatus::Locked
    } else {
        VaultStatus::Missing
    }
}

/// Crea la bóveda con la contraseña maestra y la deja desbloqueada.
pub fn create(master: &str) -> Result<(), String> {
    create_lang(master, crate::i18n::spanish())
}

/// Como [`create`] con los errores en el idioma indicado.
pub fn create_lang(master: &str, lang: crate::i18n::Lang) -> Result<(), String> {
    if master.chars().count() < MIN_MASTER_CHARS {
        return Err(crate::i18n::tf(
            lang,
            "passwords.err_master_short",
            &[&MIN_MASTER_CHARS.to_string()],
        ));
    }
    if vault_file().is_file() {
        return Err(crate::i18n::t(lang, "passwords.err_vault_exists").to_string());
    }
    let salt: [u8; SALT_LEN] = random_bytes()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_random").to_string())?;
    let key = derive_key(master, &salt, DEFAULT_ITERATIONS)?;
    let mut st = vault_lock()
        .lock()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_vault_busy").to_string())?;
    *st = VaultState {
        unlocked: true,
        key,
        salt,
        iterations: DEFAULT_ITERATIONS,
        entries: Vec::new(),
    };
    if let Err(err) = save_state(&st) {
        *st = VaultState::default();
        return Err(err);
    }
    Ok(())
}

/// Desbloquea la bóveda existente con la contraseña maestra.
pub fn unlock(master: &str) -> Result<(), String> {
    unlock_lang(master, crate::i18n::spanish())
}

/// Como [`unlock`] con los errores en el idioma indicado.
pub fn unlock_lang(master: &str, lang: crate::i18n::Lang) -> Result<(), String> {
    let bytes = std::fs::read(vault_file())
        .map_err(|_| crate::i18n::t(lang, "passwords.err_no_vault").to_string())?;
    let header = parse_header(&bytes)
        .ok_or_else(|| crate::i18n::t(lang, "passwords.err_vault_damaged").to_string())?;
    if header.iterations < MIN_ITERATIONS || header.iterations > MAX_ITERATIONS {
        return Err(crate::i18n::t(lang, "passwords.err_bad_header").to_string());
    }
    let key = derive_key(master, &header.salt, header.iterations)?;
    let plain = open_with_key(&key, &bytes, &header)
        .map_err(|_| crate::i18n::t(lang, "passwords.err_wrong_master").to_string())?;
    let text = String::from_utf8(plain)
        .map_err(|_| crate::i18n::t(lang, "passwords.err_corrupt").to_string())?;
    let entries = parse_credentials(&text);
    let mut st = vault_lock()
        .lock()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_vault_busy").to_string())?;
    *st = VaultState {
        unlocked: true,
        key,
        salt: header.salt,
        iterations: header.iterations,
        entries,
    };
    Ok(())
}

/// Bloquea la bóveda: borra la clave y las credenciales de la memoria.
pub fn lock() {
    if let Ok(mut st) = vault_lock().lock() {
        st.key.fill(0);
        st.entries.clear();
        st.unlocked = false;
    }
}

/// Copia de las credenciales en memoria (vacío si está bloqueada).
pub fn entries() -> Vec<Credential> {
    let Ok(st) = vault_lock().lock() else {
        return Vec::new();
    };
    if !st.unlocked {
        return Vec::new();
    }
    st.entries.clone()
}

/// Añade o actualiza una credencial (misma pareja sitio+usuario). Requiere bóveda desbloqueada.
pub fn add(site: &str, username: &str, password: &str, note: &str) -> Result<(), String> {
    add_lang(site, username, password, note, crate::i18n::spanish())
}

/// Como [`add`] con los errores en el idioma indicado.
pub fn add_lang(
    site: &str,
    username: &str,
    password: &str,
    note: &str,
    lang: crate::i18n::Lang,
) -> Result<(), String> {
    let site = normalize_site(site)
        .ok_or_else(|| crate::i18n::t(lang, "passwords.err_bad_site").to_string())?;
    if password.is_empty() {
        return Err(crate::i18n::t(lang, "passwords.err_empty_pass").to_string());
    }
    let username = username.trim().to_string();
    let note = note.trim().to_string();
    let mut st = vault_lock()
        .lock()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_vault_busy").to_string())?;
    if !st.unlocked {
        return Err(crate::i18n::t(lang, "passwords.err_locked").to_string());
    }
    if let Some(existing) = st
        .entries
        .iter_mut()
        .find(|c| c.site == site && c.username == username)
    {
        existing.password = password.to_string();
        existing.note = note;
    } else {
        if st.entries.len() >= MAX_ENTRIES {
            return Err(crate::i18n::tf(
                lang,
                "passwords.err_full",
                &[&MAX_ENTRIES.to_string()],
            ));
        }
        st.entries.push(Credential {
            site,
            username,
            password: password.to_string(),
            note,
        });
    }
    save_state(&st)
}

/// Elimina la entrada `index` (orden de la lista). Requiere bóveda desbloqueada.
pub fn remove(index: usize) -> Result<(), String> {
    remove_lang(index, crate::i18n::spanish())
}

/// Como [`remove`] con los errores en el idioma indicado.
pub fn remove_lang(index: usize, lang: crate::i18n::Lang) -> Result<(), String> {
    let mut st = vault_lock()
        .lock()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_vault_busy").to_string())?;
    if !st.unlocked {
        return Err(crate::i18n::t(lang, "passwords.err_locked").to_string());
    }
    if index >= st.entries.len() {
        return Err(crate::i18n::t(lang, "passwords.err_not_found").to_string());
    }
    st.entries.remove(index);
    save_state(&st)
}

/// Importa un CSV de contraseñas al estado en memoria y guarda. Devuelve `(añadidas, omitidas)`.
pub fn import_csv_text(csv: &str) -> Result<(usize, usize), String> {
    import_csv_text_lang(csv, crate::i18n::spanish())
}

/// Como [`import_csv_text`] con los errores en el idioma indicado.
pub fn import_csv_text_lang(
    csv: &str,
    lang: crate::i18n::Lang,
) -> Result<(usize, usize), String> {
    let (incoming, total_rows) = parse_csv_lang(csv, lang)?;
    let mut st = vault_lock()
        .lock()
        .map_err(|_| crate::i18n::t(lang, "passwords.err_vault_busy").to_string())?;
    if !st.unlocked {
        return Err(crate::i18n::t(lang, "passwords.err_unlock_before_import").to_string());
    }
    let (added, _dups) = merge_credentials(&mut st.entries, &incoming, MAX_ENTRIES);
    if added > 0 {
        save_state(&st)?;
    }
    Ok((added, total_rows.saturating_sub(added)))
}

/// Importa un CSV de contraseñas desde un archivo local (máximo 8 MB).
pub fn import_csv_file(path: &std::path::Path) -> Result<(usize, usize), String> {
    import_csv_file_lang(path, crate::i18n::spanish())
}

/// Como [`import_csv_file`] con los errores en el idioma indicado.
pub fn import_csv_file_lang(
    path: &std::path::Path,
    lang: crate::i18n::Lang,
) -> Result<(usize, usize), String> {
    let meta = std::fs::metadata(path)
        .map_err(|_| crate::i18n::t(lang, "passwords.err_open_file").to_string())?;
    if meta.len() > MAX_IMPORT_BYTES {
        return Err(crate::i18n::t(lang, "passwords.err_too_big").to_string());
    }
    let csv = std::fs::read_to_string(path)
        .map_err(|_| crate::i18n::t(lang, "passwords.err_not_utf8").to_string())?;
    import_csv_text_lang(&csv, lang)
}

// ---------------------------------------------------------------------------
// Autollenado y guardado en formularios de login (script inyectado en la página)
// ---------------------------------------------------------------------------

/// ¿La credencial guardada para `site` aplica al host `host`? Mismo host o subdominio de
/// `site` (`login.example.com` recibe la credencial de `example.com`).
pub fn site_matches(site: &str, host: &str) -> bool {
    if site.is_empty() || host.is_empty() {
        return false;
    }
    host == site || host.ends_with(&format!(".{site}"))
}

/// Filtra las credenciales que aplican a una URL (función pura para pruebas).
pub fn filter_credentials_for_url(all: &[Credential], url: &str) -> Vec<Credential> {
    let Some(host) = normalize_site(url) else {
        return Vec::new();
    };
    all.iter()
        .filter(|c| site_matches(&c.site, &host))
        .cloned()
        .collect()
}

/// Credenciales que aplican a la URL actual (vacío si la bóveda está bloqueada).
pub fn credentials_for_url(url: &str) -> Vec<Credential> {
    filter_credentials_for_url(&entries(), url)
}

/// Guarda o actualiza la credencial enviada desde un formulario de login. Solo actúa si la
/// bóveda está desbloqueada y la URL es un sitio web. Devuelve `true` si cambió algo.
pub fn save_from_login(page_url: &str, username: &str, password: &str) -> bool {
    if password.is_empty() {
        return false;
    }
    let Some(host) = normalize_site(page_url) else {
        return false;
    };
    let username = username.trim();
    let Ok(mut st) = vault_lock().lock() else {
        return false;
    };
    if !st.unlocked {
        return false;
    }
    // Si ya hay una credencial que aplica a este host (p. ej. `example.com` en
    // `login.example.com`) con el mismo usuario, se actualiza esa; si no, se crea con el host.
    let existing_site = st
        .entries
        .iter()
        .find(|c| c.username == username && site_matches(&c.site, &host))
        .map(|c| c.site.clone());
    let site = existing_site.unwrap_or(host);
    if let Some(existing) = st
        .entries
        .iter_mut()
        .find(|c| c.site == site && c.username == username)
    {
        if existing.password == password {
            return false;
        }
        existing.password = password.to_string();
    } else {
        if st.entries.len() >= MAX_ENTRIES {
            return false;
        }
        st.entries.push(Credential {
            site,
            username: username.to_string(),
            password: password.to_string(),
            note: String::new(),
        });
    }
    save_state(&st).is_ok()
}

/// Literal de cadena JS seguro (ASCII; escapa comillas, controles y `<`/`>`/`&`/`'`).
fn js_string(value: &str) -> String {
    let mut out = String::from("\"");
    for unit in value.encode_utf16() {
        match unit {
            0x22 => out.push_str("\\\""),
            0x27 => out.push_str("\\u0027"),
            0x5C => out.push_str("\\\\"),
            0x0A => out.push_str("\\n"),
            0x0D => out.push_str("\\r"),
            0x09 => out.push_str("\\t"),
            0x3C => out.push_str("\\u003c"),
            0x3E => out.push_str("\\u003e"),
            0x26 => out.push_str("\\u0026"),
            0x20..=0x7E => out.push(unit as u8 as char),
            other => out.push_str(&format!("\\u{other:04x}")),
        }
    }
    out.push('"');
    out
}

/// Genera el script que se inyecta en una página: rellena el login con las credenciales dadas
/// (solo las de ese sitio) y avisa por consola si el usuario envía un formulario con contraseña
/// para que Rust lo guarde en la bóveda. Pura para pruebas.
pub fn build_login_helper_script(creds: &[Credential]) -> String {
    let mut creds_json = String::from("[");
    for (index, cred) in creds.iter().enumerate() {
        if index > 0 {
            creds_json.push(',');
        }
        creds_json.push_str("{\"u\":");
        creds_json.push_str(&js_string(&cred.username));
        creds_json.push_str(",\"p\":");
        creds_json.push_str(&js_string(&cred.password));
        creds_json.push('}');
    }
    creds_json.push(']');
    LOGIN_HELPER_TEMPLATE
        .replace("__CREDS__", &creds_json)
        .replace("__SAVE_PREFIX__", &js_string(PASSWORD_SAVE_PREFIX))
}

/// Script de autollenado + captura de envío si la bóveda está desbloqueada y la URL es web.
/// `None` si está bloqueada o la URL no es un sitio web (páginas internas, `file:`, etc.).
pub fn login_helper_script(page_url: &str) -> Option<String> {
    if !matches!(status(), VaultStatus::Unlocked(_)) {
        return None;
    }
    let host = normalize_site(page_url)?;
    let creds: Vec<Credential> = filter_credentials_for_url(&entries(), &format!("https://{host}/"));
    Some(build_login_helper_script(&creds))
}

const LOGIN_HELPER_TEMPLATE: &str = r#"
(function () {
  var creds = __CREDS__;
  var SAVE_PREFIX = __SAVE_PREFIX__;
  var filled = false;

  function isVisible(el) {
    try { return !!(el && (el.offsetWidth > 0 || el.offsetHeight > 0 || el.getClientRects().length)); } catch (e) { return false; }
  }
  function hintOf(el) {
    return ((el.autocomplete || '') + ' ' + (el.name || '') + ' ' + (el.id || '') + ' ' + (el.placeholder || '')).toLowerCase();
  }
  function findUser(form, pw) {
    var scope = form || document;
    var inputs = [];
    try { inputs = Array.prototype.slice.call(scope.querySelectorAll('input')); } catch (e) { return null; }
    var before = [];
    for (var i = 0; i < inputs.length; i++) {
      var el = inputs[i];
      var t = (el.type || 'text').toLowerCase();
      if (t === 'password' || t === 'hidden' || t === 'submit' || t === 'button' || t === 'checkbox' || t === 'radio' || t === 'file' || t === 'image' || t === 'reset') continue;
      if (!isVisible(el)) continue;
      if (pw && (el.compareDocumentPosition(pw) & 4)) before.push(el);
    }
    if (before.length) {
      for (var j = before.length - 1; j >= 0; j--) {
        if (/user|email|correo|login|identifier|account|tel|phone/.test(hintOf(before[j]))) return before[j];
      }
      return before[before.length - 1];
    }
    // Formularios por pasos (p. ej. Google): el usuario puede viajar en un campo oculto.
    for (var k = 0; k < inputs.length; k++) {
      var hid = inputs[k];
      if ((hid.type || '').toLowerCase() !== 'hidden' || !hid.value) continue;
      if (/user|email|login|identifier|account/.test(hintOf(hid))) return hid;
    }
    return null;
  }
  function setVal(el, value) {
    try {
      if (el.focus) el.focus();
      el.value = value;
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    } catch (e) { try { el.value = value; } catch (e2) {} }
  }
  function tryFill() {
    if (filled || !creds.length) return filled;
    var pws = [];
    try { pws = Array.prototype.slice.call(document.querySelectorAll('input[type="password"]')); } catch (e) { return false; }
    for (var i = 0; i < pws.length; i++) {
      var pw = pws[i];
      if (!isVisible(pw) || pw.value) continue;
      var form = pw.form || (pw.closest ? pw.closest('form') : null);
      var user = findUser(form, pw);
      var cred = creds[0];
      if (user && user.value) {
        var typed = user.value.trim().toLowerCase();
        for (var c = 0; c < creds.length; c++) {
          if (creds[c].u && creds[c].u.trim().toLowerCase() === typed) { cred = creds[c]; break; }
        }
      }
      if (user && cred.u && !user.value) setVal(user, cred.u);
      setVal(pw, cred.p);
      filled = true;
      return true;
    }
    return false;
  }
  tryFill();
  if (!filled) {
    var tries = 0;
    var timer = setInterval(function () {
      tries++;
      if (tryFill() || tries > 12) clearInterval(timer);
    }, 500);
    if (document.readyState !== 'complete') document.addEventListener('DOMContentLoaded', tryFill);
  }
  document.addEventListener('submit', function (ev) {
    try {
      var form = ev.target;
      if (!form || !form.querySelector) return;
      var pw = form.querySelector('input[type="password"]');
      if (!pw || !pw.value) return;
      var user = findUser(form, pw);
      var u = user ? user.value : '';
      console.log(SAVE_PREFIX + encodeURIComponent(u || '') + '|' + encodeURIComponent(pw.value));
    } catch (e) {}
  }, true);
})();
"#;

// ---------------------------------------------------------------------------
// Acciones de la página (`https://jupiter.invalid/passwords?...`)
// ---------------------------------------------------------------------------

use crate::html::parse_query;

/// Aplica una acción `?create=`, `?unlock=`, `?lock=`, `?add=` o `?del=`. Devuelve el aviso a
/// mostrar (o `None` si la query no es una acción nuestra). No maneja `IMPORT_URL` (diálogo).
pub fn apply_action(query: &str) -> Option<String> {
    apply_action_lang(query, crate::i18n::active())
}

/// Como [`apply_action`] con los avisos en el idioma indicado.
pub fn apply_action_lang(query: &str, lang: crate::i18n::Lang) -> Option<String> {
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let pairs = parse_query(query);
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    if get("create").is_some() {
        let master = get("master").unwrap_or("");
        let confirm = get("confirm").unwrap_or("");
        if master != confirm {
            return Some(tr("passwords.mismatch").to_string());
        }
        return Some(match create_lang(master, lang) {
            Ok(()) => tr("passwords.created_ok").to_string(),
            Err(err) => tf("passwords.create_failed", &[&err]),
        });
    }
    if get("unlock").is_some() {
        let master = get("master").unwrap_or("");
        return Some(match unlock_lang(master, lang) {
            Ok(()) => tr("passwords.unlocked_ok").to_string(),
            Err(err) => tf("passwords.unlock_failed", &[&err]),
        });
    }
    if get("lock").is_some() {
        lock();
        return Some(tr("passwords.locked_ok").to_string());
    }
    if get("add").is_some() {
        let site = get("site").unwrap_or("");
        let username = get("user").unwrap_or("");
        let password = get("pass").unwrap_or("");
        let note = get("note").unwrap_or("");
        return Some(match add_lang(site, username, password, note, lang) {
            Ok(()) => tf(
                "passwords.saved_ok",
                &[&normalize_site(site).unwrap_or_else(|| site.to_string())],
            ),
            Err(err) => tf("passwords.save_failed", &[&err]),
        });
    }
    if let Some(index) = get("del").and_then(|v| v.parse::<usize>().ok()) {
        return Some(match remove_lang(index, lang) {
            Ok(()) => tr("passwords.deleted_ok").to_string(),
            Err(err) => tf("passwords.delete_failed", &[&err]),
        });
    }
    None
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

const ICON_LOCK: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="10.5" width="14" height="9.5" rx="2.2"/><path d="M8.5 10.5V7.8a3.5 3.5 0 0 1 7 0v2.7"/><circle cx="12" cy="15.2" r="1.2" fill="currentColor" stroke="none"/></svg>"#;

const PAGE_STYLE: &str = r#"
.shell{max-width:900px}
.card{padding:20px 22px;margin-bottom:14px}
.card-head{display:flex;align-items:center;gap:12px;margin-bottom:4px}
.card-icon{width:36px;height:36px;border-radius:12px;display:grid;place-items:center;color:var(--accent-text);background:var(--accent-soft);border:1px solid rgba(var(--accent-rgb),.28);flex:0 0 auto}
.card-icon svg{width:18px;height:18px}
h2{margin:0;font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:#c9cfdd;font-weight:750}
.lead{margin:10px 0 14px;color:var(--muted);font-size:13px;line-height:1.55}
.form{display:flex;flex-direction:column;gap:12px;margin-top:12px}
.form.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px;align-items:end}
.field{display:flex;flex-direction:column;gap:5px;font-size:12px;color:var(--muted);font-weight:600;min-width:0}
.field input{height:38px;border-radius:11px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:13px;padding:0 12px;outline:none;font-family:inherit;width:100%}
.field input:focus{border-color:rgba(var(--accent-rgb),.85);box-shadow:0 0 0 4px rgba(var(--accent-rgb),.16)}
.actions{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;height:38px;padding:0 15px;border-radius:11px;border:1px solid transparent;font-size:12.5px;font-weight:700;color:#141824;background:linear-gradient(135deg,var(--accent-text),var(--accent-2));cursor:pointer;font-family:inherit;text-decoration:none}
.btn.ghost{color:var(--accent-text);background:rgba(var(--accent-rgb),.10);border-color:rgba(var(--accent-rgb),.32)}
.btn.ghost:hover{background:rgba(var(--accent-rgb),.17)}
.btn.danger{color:#ffd1d1;background:rgba(255,107,107,.12);border-color:rgba(255,107,107,.32)}
.notice{margin:0 0 14px;padding:11px 14px;border-radius:12px;border:1px solid rgba(126,226,168,.28);background:rgba(126,226,168,.08);color:#c9f3da;font-size:12.5px;font-weight:600}
.toolbar{display:flex;gap:8px;flex-wrap:wrap;align-items:center;margin-bottom:14px}
.entries{list-style:none;margin:8px 0 0;padding:0;display:flex;flex-direction:column;gap:8px}
.entry{display:flex;justify-content:space-between;align-items:center;gap:14px;flex-wrap:wrap;padding:12px 14px;border-radius:13px;border:1px solid var(--border);background:rgba(255,255,255,.025)}
.entry-main{display:flex;flex-direction:column;gap:2px;min-width:170px;flex:1}
.entry-main strong{font-size:14px;color:var(--text-strong)}
.entry-main .user{font-size:12.5px;color:var(--muted);overflow-wrap:anywhere}
.entry-main .note{font-size:11.5px;color:var(--faint)}
.entry-pass{display:flex;gap:6px;align-items:center;flex-wrap:wrap}
.secret{width:150px;height:34px;border-radius:10px;border:1px solid var(--border);background:rgba(17,19,27,.9);color:var(--text-strong);font-size:12.5px;padding:0 10px;font-family:ui-monospace,Consolas,monospace}
.mini{display:inline-flex;align-items:center;height:34px;padding:0 11px;border-radius:10px;border:1px solid var(--border);background:rgba(255,255,255,.04);color:#c9cfdd;font-size:11.5px;font-weight:650;cursor:pointer;text-decoration:none;font-family:inherit}
.mini:hover{color:#fff;border-color:rgba(var(--accent-rgb),.5);background:rgba(var(--accent-rgb),.10)}
.mini.danger:hover{color:#fff;border-color:rgba(255,107,107,.55);background:rgba(255,107,107,.16)}
.form-msg{margin:0;min-height:16px;color:#ffb3b3;font-size:12px}
.empty{padding:22px 12px;text-align:center;color:var(--muted);font-size:13px}
.hint-sec{margin:12px 0 0;color:var(--muted);font-size:12px;line-height:1.55}
kbd{font:inherit;font-size:11px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid var(--border)}
code{font-family:ui-monospace,Consolas,monospace}
"#;

const PAGE_SCRIPT: &str = r#"
(function () {
  var T = window.__JUPITER_I18N || {};
  function tx(k, fb) { return T[k] || fb; }
  var form = document.getElementById('vault-form');
  var msg = document.getElementById('form-msg');
  if (form) {
    form.addEventListener('submit', function (ev) {
      var master = form.querySelector('input[name="master"]');
      var confirm = form.querySelector('input[name="confirm"]');
      if (master && master.value.length < 8) {
        ev.preventDefault();
        if (msg) msg.textContent = tx('passwords.js.master_short', 'La contraseña maestra debe tener al menos 8 caracteres.');
        return;
      }
      if (confirm && master && confirm.value !== master.value) {
        ev.preventDefault();
        if (msg) msg.textContent = tx('passwords.js.master_mismatch', 'Las contraseñas maestras no coinciden.');
      }
    });
  }
  var list = document.getElementById('entries');
  if (!list) return;
  function copyText(text, btn) {
    function done() {
      var prev = btn.textContent;
      btn.textContent = tx('passwords.js.copied', 'Copiada');
      setTimeout(function () { btn.textContent = prev; }, 1200);
    }
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, function () { fallback(); });
    } else {
      fallback();
    }
    function fallback() {
      try {
        var input = btn.parentNode.querySelector('input.secret');
        if (input) {
          input.type = 'text';
          input.focus();
          input.select();
          document.execCommand('copy');
          input.type = 'password';
        }
        done();
      } catch (e) { btn.textContent = tx('passwords.js.select_copy', 'Selecciona y copia'); }
    }
  }
  list.addEventListener('click', function (ev) {
    var btn = ev.target.closest('button');
    if (!btn) return;
    var input = btn.parentNode.querySelector('input.secret');
    if (btn.hasAttribute('data-toggle') && input) {
      var show = input.type === 'password';
      input.type = show ? 'text' : 'password';
      btn.textContent = show ? tx('passwords.js.hide', 'Ocultar') : tx('passwords.js.show', 'Mostrar');
    } else if (btn.hasAttribute('data-copy') && input) {
      copyText(input.value, btn);
    }
  });
})();
"#;

const PASSWORDS_JS_KEYS: &[&str] = &[
    "passwords.js.master_short",
    "passwords.js.master_mismatch",
    "passwords.js.copied",
    "passwords.js.select_copy",
    "passwords.js.hide",
    "passwords.js.show",
];

fn render_entry(index: usize, entry: &Credential, lang: crate::i18n::Lang) -> String {
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let site_raw = entry.site.as_str();
    let site = escape_html(site_raw);
    let user = if entry.username.trim().is_empty() {
        escape_html(tr("passwords.no_user"))
    } else {
        escape_html(entry.username.trim())
    };
    let pass = escape_html(&entry.password);
    let note = if entry.note.trim().is_empty() {
        String::new()
    } else {
        format!("<span class=\"note\">{}</span>", escape_html(entry.note.trim()))
    };
    let pass_aria = escape_html(&crate::i18n::tf(
        lang,
        "passwords.entry_pass_aria",
        &[site_raw],
    ));
    format!(
        "<li class=\"entry\"><div class=\"entry-main\"><strong>{site}</strong><span class=\"user\">{user}</span>{note}</div><div class=\"entry-pass\"><input class=\"secret\" type=\"password\" readonly value=\"{pass}\" aria-label=\"{pass_aria}\"><button type=\"button\" class=\"mini\" data-toggle>{show}</button><button type=\"button\" class=\"mini\" data-copy>{copy}</button><a class=\"mini danger\" href=\"{ACTION_PREFIX}del={index}\">{del}</a></div></li>",
        show = escape_html(tr("passwords.show")),
        copy = escape_html(tr("passwords.copy")),
        del = escape_html(tr("passwords.delete"))
    )
}

/// Genera el HTML de la página de contraseñas (función pura para pruebas).
pub fn render_page(
    status: &VaultStatus,
    entries: &[Credential],
    notice: Option<&str>,
    cfg: &Config,
    brand_tag: &str,
) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let tf = |key: &str, args: &[&str]| crate::i18n::tf(lang, key, args);
    let mut html = String::with_capacity(6144);
    html.push_str(&crate::page_theme::page_start_config(
        tr("passwords.title"),
        PAGE_STYLE,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    let subtitle = match status {
        VaultStatus::Missing => tr("passwords.subtitle_missing").to_string(),
        VaultStatus::Locked => tr("passwords.subtitle_locked").to_string(),
        VaultStatus::Unlocked(0) => tr("passwords.subtitle_unlocked_empty").to_string(),
        VaultStatus::Unlocked(1) => tr("passwords.subtitle_unlocked_one").to_string(),
        VaultStatus::Unlocked(n) => tf("passwords.subtitle_unlocked_many", &[&n.to_string()]),
    };
    html.push_str(&format!(
        "<header class=\"page-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        escape_html(tr("passwords.eyebrow")),
        escape_html(tr("passwords.title")),
        escape_html(&subtitle)
    ));
    if let Some(text) = notice.filter(|t| !t.trim().is_empty()) {
        html.push_str("<p class=\"notice\" role=\"status\">");
        html.push_str(&escape_html(text.trim()));
        html.push_str("</p>");
    }

    match status {
        VaultStatus::Missing => {
            html.push_str(&format!(
                "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_LOCK}</span><h2>{}</h2></div><p class=\"lead\">{}</p><form id=\"vault-form\" class=\"form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"hidden\" name=\"create\" value=\"1\"><label class=\"field\"><span>{}</span><input type=\"password\" name=\"master\" id=\"master\" minlength=\"8\" required autocomplete=\"new-password\" placeholder=\"{}\"></label><label class=\"field\"><span>{}</span><input type=\"password\" name=\"confirm\" id=\"confirm\" minlength=\"8\" required autocomplete=\"new-password\"></label><p class=\"form-msg\" id=\"form-msg\" role=\"alert\"></p><div class=\"actions\"><button class=\"btn\" type=\"submit\">{}</button></div></form><p class=\"hint-sec\">{}</p></section>",
                escape_html(tr("passwords.create_card")),
                escape_html(tr("passwords.create_lead")),
                escape_html(tr("passwords.master_label")),
                escape_html(tr("passwords.master_placeholder")),
                escape_html(tr("passwords.confirm_label")),
                escape_html(tr("passwords.create_btn")),
                tr("passwords.create_hint")
            ));
        }
        VaultStatus::Locked => {
            html.push_str(&format!(
                "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_LOCK}</span><h2>{}</h2></div><p class=\"lead\">{}</p><form id=\"vault-form\" class=\"form\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"hidden\" name=\"unlock\" value=\"1\"><label class=\"field\"><span>{}</span><input type=\"password\" name=\"master\" id=\"master\" required autofocus autocomplete=\"current-password\"></label><p class=\"form-msg\" id=\"form-msg\" role=\"alert\"></p><div class=\"actions\"><button class=\"btn\" type=\"submit\">{}</button></div></form><p class=\"hint-sec\">{}</p></section>",
                escape_html(tr("passwords.unlock_card")),
                escape_html(tr("passwords.unlock_lead")),
                escape_html(tr("passwords.master_label")),
                escape_html(tr("passwords.unlock_btn")),
                escape_html(tr("passwords.unlock_hint"))
            ));
        }
        VaultStatus::Unlocked(_) => {
            html.push_str(&format!(
                "<div class=\"toolbar\"><span class=\"chip\">{}</span><a class=\"btn ghost\" href=\"{ACTION_PREFIX}lock=1\">{}</a><a class=\"btn ghost\" href=\"{IMPORT_URL}\" title=\"{}\">{}</a></div>",
                escape_html(tr("passwords.unlocked_chip")),
                escape_html(tr("passwords.lock_btn")),
                escape_html(tr("passwords.import_title")),
                escape_html(tr("passwords.import_csv"))
            ));
            html.push_str(&format!(
                "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_LOCK}</span><h2>{}</h2></div><form class=\"form grid\" action=\"{ACTION_BASE}\" method=\"GET\"><input type=\"hidden\" name=\"add\" value=\"1\"><label class=\"field\"><span>{}</span><input type=\"text\" name=\"site\" placeholder=\"example.com\" required autocomplete=\"off\"></label><label class=\"field\"><span>{}</span><input type=\"text\" name=\"user\" placeholder=\"{}\" autocomplete=\"off\"></label><label class=\"field\"><span>{}</span><input type=\"password\" name=\"pass\" required autocomplete=\"off\"></label><label class=\"field\"><span>{}</span><input type=\"text\" name=\"note\" autocomplete=\"off\"></label><div class=\"actions\"><button class=\"btn\" type=\"submit\">{}</button></div></form></section>",
                escape_html(tr("passwords.add_card")),
                escape_html(tr("passwords.site_label")),
                escape_html(tr("passwords.user_label")),
                escape_html(tr("passwords.user_placeholder")),
                escape_html(tr("passwords.pass_label")),
                escape_html(tr("passwords.note_label")),
                escape_html(tr("passwords.save_btn"))
            ));
            html.push_str(&format!(
                "<section class=\"card\"><div class=\"card-head\"><span class=\"card-icon\">{ICON_LOCK}</span><h2>{}</h2></div>",
                escape_html(tr("passwords.saved_card"))
            ));
            if entries.is_empty() {
                html.push_str(&format!(
                    "<p class=\"empty\">{}</p>",
                    escape_html(tr("passwords.empty"))
                ));
            } else {
                html.push_str("<ul class=\"entries\" id=\"entries\">");
                for (index, entry) in entries.iter().enumerate() {
                    html.push_str(&render_entry(index, entry, lang));
                }
                html.push_str("</ul>");
            }
            html.push_str("</section>");
        }
    }

    html.push_str(&format!(
        "<p class=\"hint-sec\">{}</p>",
        tr("passwords.footer_hint")
    ));
    html.push_str("</main>");
    html.push_str(&crate::i18n::js_bundle(lang, PASSWORDS_JS_KEYS));
    html.push_str("<script>");
    html.push_str(PAGE_SCRIPT);
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página de contraseñas (sin aviso).
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    page_url_with_notice("", cfg, brand_tag)
}

/// URL `data:` de la página de contraseñas con un aviso (resultado de una acción/importación).
pub fn page_url_with_notice(notice: &str, cfg: &Config, brand_tag: &str) -> String {
    let status = status();
    let list = entries();
    let notice = if notice.trim().is_empty() {
        None
    } else {
        Some(notice)
    };
    crate::html::data_url(&render_page(&status, &list, notice, cfg, brand_tag))
}

/// `true` si la URL es la acción interna de importar contraseñas desde CSV.
pub fn is_import_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(IMPORT_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_salt() -> [u8; SALT_LEN] {
        [7u8; SALT_LEN]
    }

    fn test_nonce() -> [u8; NONCE_LEN] {
        [9u8; NONCE_LEN]
    }

    #[test]
    fn vault_crypto_roundtrip_wrong_master_and_tamper() {
        let salt = test_salt();
        let nonce = test_nonce();
        let plaintext = "hola ñ & contraseñas\nsegunda línea";
        let bytes = encrypt_with("maestra-segura", plaintext, MIN_ITERATIONS, &salt, &nonce).unwrap();
        assert!(bytes.starts_with(MAGIC));
        let header = parse_header(&bytes).unwrap();
        assert_eq!(header.iterations, MIN_ITERATIONS);
        assert_eq!(header.salt, salt);
        assert_eq!(header.nonce, nonce);
        assert_eq!(decrypt_with("maestra-segura", &bytes).unwrap(), plaintext);
        assert!(decrypt_with("otra-maestra", &bytes).is_err());
        let mut tampered = bytes.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(decrypt_with("maestra-segura", &tampered).is_err());
        assert!(decrypt_with("maestra-segura", b"JUPV1-corto").is_err());
        assert!(encrypt_with("x", plaintext, 0, &salt, &nonce).is_err());
        let low = encrypt_with("x", plaintext, 50, &salt, &nonce).unwrap();
        assert!(decrypt_with("x", &low).is_err());
    }

    #[test]
    fn credentials_serialize_roundtrip_with_unicode_and_controls() {
        let entries = vec![
            Credential {
                site: "example.com".to_string(),
                username: "josé@example.com".to_string(),
                password: "p@ss\tcon\tsaltos\ny & \"comillas\"".to_string(),
                note: "nota con acentos 🚀".to_string(),
            },
            Credential {
                site: "banco.example".to_string(),
                username: String::new(),
                password: "1234".to_string(),
                note: String::new(),
            },
        ];
        let text = serialize_credentials(&entries);
        assert_eq!(text.lines().count(), 2);
        assert_eq!(parse_credentials(&text), entries);
        assert!(parse_credentials("linea rota\n\t\t\t\n").is_empty());
    }

    #[test]
    fn normalize_site_accepts_urls_and_hosts() {
        assert_eq!(
            normalize_site("https://www.Ejemplo.com:443/login?x=1"),
            Some("ejemplo.com".to_string())
        );
        assert_eq!(normalize_site("  usuario@Sub.Dominio.org/ruta "), Some("sub.dominio.org".to_string()));
        assert_eq!(normalize_site("accounts.google.com"), Some("accounts.google.com".to_string()));
        assert_eq!(normalize_site("localhost"), Some("localhost".to_string()));
        assert_eq!(normalize_site(""), None);
        assert_eq!(normalize_site("no vale"), None);
        assert_eq!(normalize_site("https://"), None);
    }

    #[test]
    fn parse_csv_handles_chrome_edge_and_firefox_exports() {
        let chrome = "\u{feff}name,url,username,password,note\r\n\"Mi, banco\",https://www.Banco.example/login,ana@example.com,\"p@ss,\"\"doble\"\"\",\"nota con\r\nsalto\"\r\nYouTube,https://youtube.com/,ana@gmail.com,clave123,\r\nSin pass,https://vacio.example/,ana@example.com,,ignorada\r\nDuplicado,https://banco.example/otra,ana@example.com,otra,\r\nMal URL,no-es-url,ana,clave,\r\n";
        let (parsed, total) = parse_csv(chrome).unwrap();
        assert_eq!(total, 5);
        assert_eq!(parsed.len(), 2, "{parsed:?}");
        assert_eq!(parsed[0].site, "banco.example");
        assert_eq!(parsed[0].username, "ana@example.com");
        assert_eq!(parsed[0].password, "p@ss,\"doble\"");
        assert_eq!(parsed[0].note, "nota con\r\nsalto");
        assert_eq!(parsed[1].site, "youtube.com");
        assert_eq!(parsed[1].password, "clave123");

        let firefox = "url,username,password,httpRealm,formActionOrigin,guid,timeCreated,timeLastUsed,timePasswordChanged\nhttps://example.org,pepe,secreta,,,guid-1,1,2,3\n";
        let (parsed, total) = parse_csv(firefox).unwrap();
        assert_eq!((parsed.len(), total), (1, 1));
        assert_eq!(parsed[0].site, "example.org");
        assert_eq!(parsed[0].username, "pepe");

        assert!(parse_csv("").is_err());
        assert!(parse_csv("a,b,c\n1,2,3\n").is_err());
    }

    #[test]
    fn merge_credentials_skips_duplicates_and_respects_cap() {
        let mut existing = vec![Credential {
            site: "example.com".to_string(),
            username: "ana".to_string(),
            password: "uno".to_string(),
            note: String::new(),
        }];
        let incoming = vec![
            Credential {
                site: "example.com".to_string(),
                username: "ana".to_string(),
                password: "otra".to_string(),
                note: String::new(),
            },
            Credential {
                site: "example.com".to_string(),
                username: "luis".to_string(),
                password: "dos".to_string(),
                note: String::new(),
            },
            Credential {
                site: "nuevo.example".to_string(),
                username: "ana".to_string(),
                password: "tres".to_string(),
                note: String::new(),
            },
        ];
        let (added, skipped) = merge_credentials(&mut existing, &incoming, 2);
        assert_eq!((added, skipped), (1, 2));
        assert_eq!(existing[1].username, "luis");
        assert_eq!(existing[0].password, "uno");
    }

    #[test]
    fn query_actions_parse_without_touching_disk() {
        assert_eq!(apply_action("nada=1"), None);
        // El aviso depende del locale activo: fijamos ambos idiomas para no depender del sistema.
        let es = apply_action_lang("lock=1", crate::i18n::by_code("es").unwrap()).unwrap();
        assert!(es.contains("bloqueada"), "{es}");
        let en = apply_action_lang("lock=1", crate::i18n::english()).unwrap();
        assert!(en.contains("Vault locked"), "{en}");
        let pairs = parse_query("master=a+b%26c%C3%B1&add=1&site=ex%40mple.com");
        assert_eq!(pairs[0].1, "a b&cñ");
        assert_eq!(pairs[2].1, "ex@mple.com");
        // Unlock sin bóveda no escribe nada y devuelve un aviso legible.
        let res = apply_action("unlock=1&master=x");
        assert!(res.is_some());
    }

    #[test]
    fn render_pages_by_status_escape_and_show_controls() {
        let cfg = Config::default();
        let missing = render_page(&VaultStatus::Missing, &[], None, &cfg, "CEF");
        assert!(missing.contains("<title>Contraseñas</title>"));
        assert!(missing.contains("name=\"create\" value=\"1\""));
        assert!(missing.contains("name=\"confirm\""));
        assert!(missing.contains("PBKDF2-HMAC-SHA256"));
        assert!(missing.contains("vault.bin</code>"));

        let locked = render_page(&VaultStatus::Locked, &[], Some("Ojo <script>"), &cfg, "CEF");
        assert!(locked.contains("name=\"unlock\" value=\"1\""));
        assert!(locked.contains("Ojo &lt;script&gt;"));
        assert!(!locked.contains("<script>alert"));

        let entries = vec![Credential {
            site: "example.com".to_string(),
            username: "ana <b>".to_string(),
            password: "s3cr3t\"&".to_string(),
            note: "nota & más".to_string(),
        }];
        let unlocked = render_page(&VaultStatus::Unlocked(1), &entries, None, &cfg, "CEF");
        assert!(unlocked.contains("name=\"add\" value=\"1\""));
        assert!(unlocked.contains("href=\"https://jupiter.invalid/passwords?lock=1\""));
        assert!(unlocked.contains("href=\"https://jupiter.invalid/passwords/import\""));
        assert!(unlocked.contains("ana &lt;b&gt;"));
        assert!(unlocked.contains("value=\"s3cr3t&quot;&amp;\""));
        assert!(unlocked.contains("nota &amp; más"));
        assert!(unlocked.contains("data-toggle"));
        assert!(unlocked.contains("data-copy"));
        assert!(unlocked.contains("del=0"));
        assert!(unlocked.contains("navigator.clipboard"));

        let empty = render_page(&VaultStatus::Unlocked(0), &[], None, &cfg, "CEF");
        assert!(empty.contains("Aún no hay contraseñas guardadas"));
        assert!(!empty.contains("id=\"entries\""));
        let two = render_page(&VaultStatus::Unlocked(2), &entries, None, &cfg, "CEF");
        assert!(two.contains("2 entradas guardadas"));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let entries = vec![Credential {
            site: "example.com".to_string(),
            username: String::new(),
            password: "x".to_string(),
            note: String::new(),
        }];
        let html = render_page(&VaultStatus::Unlocked(1), &entries, None, &cfg, "CEF");
        assert!(html.contains("<title>Passwords</title>"));
        assert!(html.contains("Vault unlocked in this session · 1 saved entry"));
        assert!(html.contains("(no username)"));
        assert!(html.contains("Password for example.com"));
        assert!(html.contains("data-toggle>Show</button>"));
        assert!(html.contains("\"passwords.js.copied\":\"Copied\""));
        let out = apply_action_lang("create=1&master=123&confirm=456", crate::i18n::english());
        assert!(out.unwrap().contains("do not match"));
        cfg.language = "ru".to_string();
        let ru = render_page(&VaultStatus::Missing, &[], None, &cfg, "CEF");
        assert!(ru.contains("<title>Пароли</title>"));
        assert!(ru.contains("Создать хранилище"));
        assert!(ru.contains("Мастер-пароль"));
        let out_ru = apply_action_lang("unlock=1&master=x", crate::i18n::by_code("ru").unwrap());
        assert!(out_ru.unwrap().contains("Не удалось разблокировать"));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in PASSWORDS_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }

    #[test]
    fn credentials_match_host_and_subdomains_safely() {
        let all = vec![
            Credential {
                site: "example.com".to_string(),
                username: "ana".to_string(),
                password: "uno".to_string(),
                note: String::new(),
            },
            Credential {
                site: "accounts.google.com".to_string(),
                username: "g".to_string(),
                password: "dos".to_string(),
                note: String::new(),
            },
            Credential {
                site: "otro.org".to_string(),
                username: "o".to_string(),
                password: "tres".to_string(),
                note: String::new(),
            },
        ];
        let exact = filter_credentials_for_url(&all, "https://www.Example.com/login?x=1");
        assert_eq!(exact.len(), 1);
        assert_eq!(exact[0].username, "ana");
        let sub = filter_credentials_for_url(&all, "https://login.example.com/");
        assert_eq!(sub.len(), 1);
        assert_eq!(
            filter_credentials_for_url(&all, "https://accounts.google.com/signin").len(),
            1
        );
        assert!(filter_credentials_for_url(&all, "https://google.com/").is_empty());
        assert!(filter_credentials_for_url(&all, "https://evil-example.com/").is_empty());
        assert!(filter_credentials_for_url(&all, "https://example.com.evil.org/").is_empty());
        assert!(filter_credentials_for_url(&all, "data:text/html,hola").is_empty());
        assert!(site_matches("example.com", "example.com"));
        assert!(!site_matches("example.com", "example.com.evil.org"));
    }

    #[test]
    fn login_helper_script_escapes_creds_and_is_opt_in_when_unlocked() {
        let creds = vec![Credential {
            site: "example.com".to_string(),
            username: "ana</script>'\"&".to_string(),
            password: "p<&>\"'\n\\".to_string(),
            note: String::new(),
        }];
        let js = build_login_helper_script(&creds);
        assert!(js.contains("\"__JUPITER_PW_SAVE__\""));
        assert!(js.contains("SAVE_PREFIX"));
        assert!(!js.contains("</script>"));
        assert!(js.contains("\\u003c/script\\u003e"));
        assert!(js.contains("\\u0026"));
        assert!(js.contains("p\\u003c\\u0026\\u003e"));
        assert!(js.contains("addEventListener('submit'"));
        let empty = build_login_helper_script(&[]);
        assert!(empty.contains("var creds = [];"));
        assert!(empty.contains("addEventListener('submit'"));
        // En tests la bóveda está bloqueada: no se inyecta nada; páginas internas tampoco.
        assert!(login_helper_script("https://example.com/login").is_none());
        assert!(login_helper_script("data:text/html,hola").is_none());
    }

    #[test]
    fn import_action_accepts_internal_url_only() {
        assert!(is_import_action(IMPORT_URL));
        assert!(is_import_action("https://jupiter.invalid/passwords/import?x=1"));
        assert!(!is_import_action("https://jupiter.invalid/passwords/importar"));
        assert!(!is_import_action("https://example.com/passwords/import"));
    }
}
