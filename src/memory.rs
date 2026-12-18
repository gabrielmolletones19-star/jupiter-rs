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
}
