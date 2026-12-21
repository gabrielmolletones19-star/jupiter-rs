//! Presión de memoria del sistema y selección LRU de pestañas para Memory Saver.
//!
//! - Windows: `GlobalMemoryStatusEx` (RAM física disponible).
//! - Linux: `MemAvailable` de `/proc/meminfo`.
//! - Si el sistema no lo expone, devuelve `None` y sólo actúa el criterio por tiempo.

/// RAM disponible del sistema en MiB.
pub fn available_mb() -> Option<u64> {
    platform_available_mb()
}

#[cfg(target_os = "windows")]
fn platform_available_mb() -> Option<u64> {
    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }

    let mut status = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok != 0 {
        Some(status.ull_avail_phys / (1024 * 1024))
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn platform_available_mb() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemAvailable:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb / 1024);
        }
    }
    None
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn platform_available_mb() -> Option<u64> {
    None
}

/// Huella de memoria aproximada (PSS sumada) de todos los procesos de Jupiter, en MiB.
/// En Linux lee `/proc/<pid>/smaps_rollup` de los procesos cuyo ejecutable es este binario;
/// en otras plataformas devuelve `None` (se usa la variación de RAM disponible).
pub fn total_footprint_mb() -> Option<u64> {
    platform_total_footprint_mb()
}

#[cfg(target_os = "linux")]
fn platform_total_footprint_mb() -> Option<u64> {
    let exe = std::fs::read_link("/proc/self/exe").ok()?;
    let name = exe.file_name()?.to_string_lossy().into_owned();
    let mut total_kb = 0u64;
    let mut found = false;
    for entry in std::fs::read_dir("/proc").ok()? {
        let Ok(entry) = entry else { continue };
        let fname = entry.file_name();
        let pid = fname.to_string_lossy();
        if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(link) = std::fs::read_link(entry.path().join("exe")) else {
            continue;
        };
        if link.file_name().and_then(|n| n.to_str()) != Some(name.as_str()) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path().join("smaps_rollup")) else {
            continue;
        };
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("Pss:") {
                if let Some(kb) = rest.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                    if kb > 0 {
                        total_kb = total_kb.saturating_add(kb);
                        found = true;
                    }
                }
                break;
            }
        }
    }
    found.then_some(total_kb / 1024)
}

#[cfg(not(target_os = "linux"))]
fn platform_total_footprint_mb() -> Option<u64> {
    None
}

/// Texto compacto del indicador de Memory Saver en la barra.
pub fn indicator_text(sleeps: u32, freed_mb: u64) -> String {
    if sleeps == 0 {
        "◌ 0".to_string()
    } else if freed_mb == 0 {
        format!("◌ {sleeps}")
    } else {
        format!("◌ {sleeps} · ~{freed_mb} MB")
    }
}

/// Ordena pestañas candidatas de la menos usada a la más usada (LRU):
/// recibe `(id, segundos_inactiva)` y devuelve primero las de mayor inactividad.
pub fn lru_order(candidates: &[(u32, u64)]) -> Vec<u32> {
    let mut sorted = candidates.to_vec();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    sorted.into_iter().map(|(id, _)| id).collect()
}

/// ¿Hay que dormir por presión? `available` y `threshold` en MiB.
pub fn under_pressure(available_mb: u64, threshold_mb: u64) -> bool {
    threshold_mb > 0 && available_mb < threshold_mb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lru_puts_most_idle_first() {
        let ids = lru_order(&[(1, 10), (2, 300), (3, 45), (4, 300)]);
        assert_eq!(ids[0], 2);
        assert_eq!(ids[1], 4);
        assert_eq!(ids[2], 3);
        assert_eq!(ids[3], 1);
    }

    #[test]
    fn pressure_check() {
        assert!(under_pressure(300, 512));
        assert!(!under_pressure(600, 512));
        assert!(!under_pressure(10, 0));
    }

    #[test]
    fn indicator_text_is_compact() {
        assert_eq!(indicator_text(0, 0), "◌ 0");
        assert_eq!(indicator_text(1, 0), "◌ 1");
        assert_eq!(indicator_text(2, 148), "◌ 2 · ~148 MB");
        // En Linux debe poder medir la huella del propio proceso de test.
        #[cfg(target_os = "linux")]
        assert!(total_footprint_mb().map(|mb| mb > 0).unwrap_or(false));
    }
}
