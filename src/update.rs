//! Fachada CEF de la página interna de Actualizaciones compartida en `jupiter-core`.
//!
//! El HTML/JS de comprobación de GitHub Releases y el aplicador nativo (descarga con `ureq`,
//! verificación SHA-256 con `ring`, parseo con `serde_json`) viven en `jupiter_core::update`;
//! aquí se inyectan la versión del binario y el tema/marca CEF activos, se inicia la descarga
//! en un hilo y se aplica el paquete en el hilo UI. También contiene el helper
//! `--apply-update <ruta> [--after=<pid>]` que espera a que termine Jupiter y ejecuta el
//! instalador.

use std::sync::atomic::{AtomicBool, Ordering};

use cef::*;
use jupiter_core::update::{ApplyUpdateArgs, DownloadedUpdate, OPEN_URL, is_install_action};

static UPDATE_RUNNING: AtomicBool = AtomicBool::new(false);

/// `true` si la URL es la acción interna que abre esta página (`jupiter.invalid/update`).
pub fn handle_action(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(OPEN_URL) else {
        return false;
    };
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

/// URL `data:` de la página de actualizaciones con la versión del binario y el tema activos.
pub fn page_url() -> String {
    jupiter_core::update::page_url(
        env!("CARGO_PKG_VERSION"),
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

fn page_url_progress() -> String {
    jupiter_core::update::page_url_progress(
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

fn page_url_result(notice: &str, is_error: bool) -> String {
    jupiter_core::update::page_url_result(
        notice,
        is_error,
        &crate::page_theme::current_config(),
        crate::page_theme::BRAND_TAG,
    )
}

#[derive(Clone)]
enum UpdateOutcome {
    Error(String),
    Downloaded(DownloadedUpdate),
}

wrap_task! {
    struct CloseAfterUpdateTask {}
    impl Task {
        fn execute(&self) {
            let window = crate::state::state()
                .lock()
                .ok()
                .and_then(|st| st.window.clone());
            if let Some(window) = window {
                window.close();
            }
        }
    }
}

wrap_task! {
    struct UpdateFinishedTask {
        tab_id: u32,
        outcome: UpdateOutcome,
    }
    impl Task {
        fn execute(&self) {
            match &self.outcome {
                UpdateOutcome::Error(message) => {
                    crate::engine::backend()
                        .navigate(self.tab_id, &page_url_result(message, true));
                }
                UpdateOutcome::Downloaded(update) => {
                    let lang = crate::page_theme::current_config().lang();
                    let tr = |key: &'static str| -> &'static str {
                        jupiter_core::i18n::t(lang, key)
                    };
                    let tf = |key: &str, args: &[&str]| {
                        jupiter_core::i18n::tf(lang, key, args)
                    };
                    let size_mb = update.size as f64 / 1_048_576.0;
                    let hash_line = if update.digest_verified {
                        tr("update.hash_verified")
                    } else {
                        tr("update.hash_calculated")
                    };
                    if update.is_installer {
                        match launch_apply_helper(&update.path) {
                            Ok(()) => {
                                let notice = tf(
                                    "update.installer_started",
                                    &[
                                        &update.tag,
                                        &format!("{size_mb:.1}"),
                                        hash_line,
                                        &update.sha256,
                                    ],
                                );
                                crate::engine::backend()
                                    .navigate(self.tab_id, &page_url_result(&notice, false));
                                let mut task = CloseAfterUpdateTask::new();
                                post_task(ThreadId::UI, Some(&mut task));
                            }
                            Err(err) => {
                                let notice = tf("update.installer_failed", &[&err]);
                                crate::engine::backend().navigate(
                                    self.tab_id,
                                    &page_url_result(&notice, true),
                                );
                            }
                        }
                    } else {
                        let notice = tf(
                            "update.portable_ready",
                            &[
                                &update.tag,
                                &format!("{size_mb:.1}"),
                                hash_line,
                                &update.sha256,
                                &update.asset_name,
                                &update.path.display().to_string(),
                            ],
                        );
                        crate::engine::backend()
                            .navigate(self.tab_id, &page_url_result(&notice, false));
                    }
                }
            }
        }
    }
}

fn launch_apply_helper(path: &std::path::Path) -> Result<(), String> {
    let lang = crate::page_theme::current_config().lang();
    let exe = std::env::current_exe()
        .map_err(|_| jupiter_core::i18n::t(lang, "update.err_locate_exe").to_string())?;
    std::process::Command::new(exe)
        .arg("--apply-update")
        .arg(path)
        .arg(format!("--after={}", std::process::id()))
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// Inicia (o reutiliza si ya está en marcha) la descarga nativa de la última release y navega
/// `tab_id` a la página de progreso. Al terminar, una tarea del hilo UI muestra el resultado y
/// aplica el instalador (o deja el portable verificado).
pub fn start_install(tab_id: u32) {
    crate::engine::backend().navigate(tab_id, &page_url_progress());
    if UPDATE_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let lang = crate::page_theme::current_config().lang();
    std::thread::spawn(move || {
        let outcome =
            match jupiter_core::update::download_latest_lang(env!("CARGO_PKG_VERSION"), lang) {
                Ok(update) => UpdateOutcome::Downloaded(update),
                Err(message) => UpdateOutcome::Error(message),
            };
        UPDATE_RUNNING.store(false, Ordering::SeqCst);
        let mut task = UpdateFinishedTask::new(tab_id, outcome);
        post_task(ThreadId::UI, Some(&mut task));
    });
}

/// `true` si la URL es la acción interna de instalar la actualización.
pub fn is_install(url: &str) -> bool {
    is_install_action(url)
}

fn log_apply(path: &std::path::Path, message: &str) {
    use std::io::Write as _;
    let dir = jupiter_core::update::updates_dir();
    let _ = std::fs::create_dir_all(&dir);
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("{secs} {path:?}: {message}\n");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("apply.log"))
    {
        let _ = file.write_all(line.as_bytes());
    }
}

#[cfg(target_os = "windows")]
fn wait_for_pid(pid: u32, timeout: std::time::Duration) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
        fn WaitForSingleObject(handle: *mut std::ffi::c_void, millis: u32) -> u32;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let millis = timeout.as_millis().min(u32::MAX as u128) as u32;
    unsafe {
        let handle = OpenProcess(SYNCHRONIZE, 0, pid);
        if !handle.is_null() {
            let _ = WaitForSingleObject(handle, millis);
            let _ = CloseHandle(handle);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn wait_for_pid(pid: u32, timeout: std::time::Duration) {
    let start = std::time::Instant::now();
    let proc_dir = std::path::PathBuf::from(format!("/proc/{pid}"));
    while start.elapsed() < timeout {
        if !proc_dir.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Helper `--apply-update <ruta> [--after=<pid>]`: espera a que termine Jupiter, ejecuta el
/// paquete descargado (instalador `.exe` con `/SILENT /NORESTART`; `.cmd`/`.bat`/`.ps1`/`.sh`
/// para pruebas/desarrollo) y sale sin inicializar CEF.
pub fn apply_update_helper(args: ApplyUpdateArgs) -> Result<(), &'static str> {
    if let Some(pid) = args.after_pid {
        wait_for_pid(pid, std::time::Duration::from_secs(90));
    }
    if !args.path.is_file() {
        log_apply(&args.path, "no existe el archivo de actualización");
        return Err(jupiter_core::i18n::t(
            jupiter_core::i18n::active(),
            "update.err_apply_missing",
        ));
    }
    let ext = args
        .path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    #[cfg(target_os = "windows")]
    let mut cmd = if ext == "cmd" || ext == "bat" {
        let mut c = std::process::Command::new("cmd");
        c.arg("/C").arg(&args.path);
        c
    } else if ext == "ps1" {
        let mut c = std::process::Command::new("powershell");
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&args.path);
        c
    } else if ext == "exe" {
        let mut c = std::process::Command::new(&args.path);
        c.args(["/SILENT", "/NORESTART"]);
        c
    } else {
        std::process::Command::new(&args.path)
    };
    #[cfg(not(target_os = "windows"))]
    let mut cmd = if ext == "sh" {
        let mut c = std::process::Command::new("sh");
        c.arg(&args.path);
        c
    } else {
        std::process::Command::new(&args.path)
    };
    match cmd.spawn() {
        Ok(_) => {
            log_apply(&args.path, "lanzado");
            Ok(())
        }
        Err(err) => {
            log_apply(&args.path, &format!("no se pudo ejecutar: {err}"));
            Err(jupiter_core::i18n::t(
                jupiter_core::i18n::active(),
                "update.err_apply_run",
            ))
        }
    }
}
