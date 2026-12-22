//! Recursos de Windows: icono, metadatos y manifest con SegmentHeap.

fn main() {
    // Linux: libcef debe quedar antes que libc en DT_NEEDED. Algunas dependencias nativas
    // (p. ej. `libc` que entra con `ring`/`getrandom`) emiten `#[link]` con -lc/-lm/-lrt/
    // -lpthread; si esos argumentos preceden a -lcef, `CefInitialize` falla al arrancar con
    // «close symbol missing» porque `scoped_file_linux.cc` resuelve `dlsym(RTLD_NEXT, "close")`
    // y no encuentra libc detrás de libcef. Adelantar -lcef aquí evita depender del orden de
    // las dependencias.
    #[cfg(target_os = "linux")]
    println!("cargo:rustc-link-lib=dylib=cef");

    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "Jupiter Rust")
            .set("FileDescription", "Jupiter Rust");
        res.set_manifest(MANIFEST);
        if let Err(err) = res.compile() {
            println!("cargo:warning=no se pudo incrustar icono/manifest Windows: {err}");
        }
    }
}

/// DPI awareness por monitor (PerMonitorV2) declarada en el manifest desde el arranque
/// (práctica recomendada por CEF; CEF también la activa al iniciar). Las capturas
/// PrintWindow desde un proceso DPI-unaware (p. ej. PowerShell) salen recortadas a 125 %.
/// SegmentHeap: Windows devuelve antes a la RAM liberada tras picos (imágenes/JSON).
/// El manifest también aplica a los procesos hijo de CEF (mismo ejecutable).
#[cfg(target_os = "windows")]
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
</assembly>
"#;
