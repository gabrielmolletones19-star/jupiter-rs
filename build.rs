//! Recursos de Windows: icono, metadatos y manifest con SegmentHeap.

fn main() {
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

/// SegmentHeap: Windows devuelve antes a la RAM liberada tras picos (imágenes/JSON).
/// El manifest también aplica a los procesos hijo de CEF (mismo ejecutable).
#[cfg(target_os = "windows")]
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
</assembly>
"#;
