//! Instancia única y apertura de URLs desde la línea de comandos (Windows).
//!
//! Al arrancar, si ya hay otra instancia con el mismo perfil (misma carpeta de datos), se le
//! envían los argumentos por un named pipe y este proceso sale. La instancia en marcha abre
//! las URLs en pestañas nuevas y trae la ventana al frente. El nombre del pipe depende de
//! `config::data_dir()`, así que un Jupiter portable y uno instalado pueden convivir.
//! En plataformas no-Windows las URLs iniciales de argv se abren igual; falta el socket Unix.

use cef::*;
use std::sync::{Mutex, OnceLock};

const SHOW_LINE: &str = "__SHOW__";
const MAX_LINE: usize = 2048;

#[derive(Default)]
struct Pending {
    urls: Vec<String>,
    show: bool,
}

static PENDING: OnceLock<Mutex<Pending>> = OnceLock::new();

fn pending() -> &'static Mutex<Pending> {
    PENDING.get_or_init(|| Mutex::new(Pending::default()))
}

/// Argumentos de la línea de comandos que son URLs (ignora flags `--...`).
pub fn url_args<I: IntoIterator<Item = String>>(args: I) -> Vec<String> {
    args.into_iter()
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty() && !a.starts_with('-'))
        .map(|a| a.chars().take(MAX_LINE).collect())
        .collect()
}

/// FNV-1a 64-bit determinista (no depende de `RandomState`).
#[cfg(any(windows, test))]
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Nombre del pipe por perfil (misma carpeta de datos → misma instancia).
#[cfg(any(windows, test))]
fn pipe_name_for_dir(dir: &std::path::Path) -> String {
    let text = dir.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
    let text = text.trim_end_matches('/');
    format!(r"\\.\pipe\jupiter-rs-{:016x}", fnv1a(text.as_bytes()))
}

/// Parte el payload recibido del pipe en líneas no vacías y acotadas.
#[cfg(any(windows, test))]
fn parse_payload(bytes: &[u8], out: &mut Vec<String>) {
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        out.push(line.chars().take(MAX_LINE).collect());
    }
}

/// Añade URLs (y opcionalmente la orden de mostrar ventana) a la cola de la instancia.
pub fn push_pending(urls: &[String], show: bool) {
    if let Ok(mut p) = pending().lock() {
        for u in urls {
            p.urls.push(u.clone());
        }
        p.show |= show;
    }
}

/// Envía los argumentos a la instancia ya en marcha. Devuelve `true` si se entregaron.
#[cfg(windows)]
pub fn forward_to_running(urls: &[String]) -> bool {
    let name = pipe_name_for_dir(&crate::config::data_dir());
    let Ok(mut pipe) = std::fs::OpenOptions::new().write(true).open(&name) else {
        return false;
    };
    use std::io::Write;
    let mut payload = String::new();
    for u in urls {
        let clean = u.replace(['\r', '\n'], " ");
        if !clean.trim().is_empty() {
            payload.push_str(&clean);
            payload.push('\n');
        }
    }
    payload.push_str(SHOW_LINE);
    payload.push('\n');
    pipe.write_all(payload.as_bytes()).is_ok() && pipe.flush().is_ok()
}

#[cfg(not(windows))]
pub fn forward_to_running(_urls: &[String]) -> bool {
    false
}

/// Lanza el hilo que escucha conexiones de nuevas instancias (Windows named pipe).
#[cfg(windows)]
pub fn listen() {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(
            name: *const u16,
            open_mode: u32,
            pipe_mode: u32,
            max_instances: u32,
            out_buffer_size: u32,
            in_buffer_size: u32,
            default_timeout: u32,
            security_attributes: *mut c_void,
        ) -> *mut c_void;
        fn ConnectNamedPipe(handle: *mut c_void, overlapped: *mut c_void) -> i32;
        fn ReadFile(
            handle: *mut c_void,
            buffer: *mut u8,
            to_read: u32,
            read: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn DisconnectNamedPipe(handle: *mut c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GetLastError() -> u32;
    }

    let name = pipe_name_for_dir(&crate::config::data_dir());
    let wide: Vec<u16> = std::ffi::OsStr::new(&name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    std::thread::Builder::new()
        .name("jupiter-single-instance".into())
        .spawn(move || unsafe {
            const PIPE_ACCESS_INBOUND: u32 = 0x0000_0001;
            const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
            const PIPE_WAIT: u32 = 0x0000_0000;
            const PIPE_UNLIMITED_INSTANCES: u32 = 255;
            const ERROR_PIPE_CONNECTED: u32 = 535;
            let invalid = -1isize as *mut c_void;
            loop {
                let handle = CreateNamedPipeW(
                    wide.as_ptr(),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_WAIT,
                    PIPE_UNLIMITED_INSTANCES,
                    0,
                    4096,
                    0,
                    std::ptr::null_mut(),
                );
                if handle.is_null() || handle == invalid {
                    return;
                }
                let connected = ConnectNamedPipe(handle, std::ptr::null_mut());
                if connected != 0 || GetLastError() == ERROR_PIPE_CONNECTED {
                    let mut bytes = Vec::new();
                    let mut buf = [0u8; 1024];
                    loop {
                        let mut read: u32 = 0;
                        let ok = ReadFile(
                            handle,
                            buf.as_mut_ptr(),
                            buf.len() as u32,
                            &mut read,
                            std::ptr::null_mut(),
                        );
                        if ok == 0 || read == 0 {
                            break;
                        }
                        bytes.extend_from_slice(&buf[..read as usize]);
                        if bytes.len() > 64 * 1024 {
                            break;
                        }
                    }
                    let mut lines = Vec::new();
                    parse_payload(&bytes, &mut lines);
                    let mut show = false;
                    let mut urls = Vec::new();
                    for line in lines {
                        if line == SHOW_LINE {
                            show = true;
                        } else {
                            urls.push(line);
                        }
                    }
                    push_pending(&urls, show);
                    let mut task = FlushPending::new();
                    post_task(ThreadId::UI, Some(&mut task));
                }
                DisconnectNamedPipe(handle);
                CloseHandle(handle);
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn listen() {}

wrap_task! {
    struct FlushPending {}
    impl Task {
        fn execute(&self) {
            flush_pending();
        }
    }
}

/// Abre las URLs pendientes (argumentos iniciales o recibidas de otra instancia) si la ventana
/// ya existe; si llegan durante el arranque se quedan en la cola hasta `on_window_created`.
pub fn flush_pending() {
    let ready = crate::state::STATE
        .get()
        .and_then(|m| m.lock().ok().map(|st| st.window.is_some()))
        .unwrap_or(false);
    if !ready {
        return;
    }
    let (urls, show) = match pending().lock() {
        Ok(mut p) => (
            std::mem::take(&mut p.urls),
            std::mem::replace(&mut p.show, false),
        ),
        Err(_) => return,
    };
    if urls.is_empty() && !show {
        return;
    }
    for url in urls {
        let normalized = crate::state::normalize_input(&url);
        if !normalized.is_empty() && normalized != "about:blank" {
            crate::browser::open_tab(normalized, true);
        }
    }
    if show {
        crate::browser::focus_window();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_instance_helpers_are_stable() {
        #[cfg(windows)]
        {
            let a = pipe_name_for_dir(std::path::Path::new(r"C:\Users\X\JupiterRust"));
            let b = pipe_name_for_dir(std::path::Path::new(r"c:\users\x\jupiterrust\"));
            let c = pipe_name_for_dir(std::path::Path::new(r"C:\Users\X\data"));
            assert!(a.starts_with(r"\\.\pipe\jupiter-rs-"));
            assert_eq!(a, b);
            assert_ne!(a, c);
        }
        let long = "x".repeat(MAX_LINE + 10);
        let payload = format!(" https://example.com/a \n\n__SHOW__\n{}\n", long);
        let mut out = Vec::new();
        parse_payload(payload.as_bytes(), &mut out);
        assert_eq!(out[0], "https://example.com/a");
        assert_eq!(out[1], "__SHOW__");
        assert_eq!(out[2].chars().count(), MAX_LINE);
        let args = url_args(
            ["--flag", "https://example.com", "", "example.org"]
                .into_iter()
                .map(String::from),
        );
        assert_eq!(args, vec!["https://example.com", "example.org"]);
    }
}
