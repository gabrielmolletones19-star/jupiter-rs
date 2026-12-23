# Jupiter Wry PoC (`experiments/wry-poc`)

PoC experimental y **crate independiente** (no pertenece al workspace de `jupiter-rs`)
para evaluar `wry` + `tao` como alternativa ligera a CEF en Jupiter.

- **Windows**: `wry` monta **WebView2** (Chromium/Edge del sistema) como webview hijo
  (`build_as_child`) dentro de una ventana nativa de `tao` (Win32).
- **Linux**: `wry` monta **WebKitGTK** (`build_gtk`) sobre un `gtk::Fixed` dentro de la
  ventana GTK de `tao` (X11 y Wayland). *El camino Linux está escrito contra la API
  documentada pero no se compiló ni ejecutó en esta sesión (todo se validó en Windows).*
- **Tauri** va una capa por encima de `wry` (CLI, IPC tipado, plugins, bundler,
  empaquetado, menús/tray/diálogos); aquí se usa `wry` directo para medir la base.

![Captura en Windows](docs/captura-windows.png)

## Qué demuestra

- Ventana nativa `tao` (1100×740 lógica, se adapta a DPI y resize).
- **Tres WebViews hijos** en la misma ventana y el mismo `WebContext`:
  1. barra superior HTML (`src/chrome.html`, 46 px lógicos): pestañas, URL, atrás,
     adelante, recargar y DevTools;
  2. pestaña 1 (página de inicio interna `src/start.html` o la URL del argumento);
  3. pestaña 2 (oculta al inicio; se muestra con `set_visible`).
- **Multipestaña**: cambio con clic en la barra, `Ctrl+Tab` (cicla), `Ctrl+1`/`Ctrl+2`.
  La pestaña inactiva se oculta pero **sigue viva** (no se destruye).
- Navegación real: barra de URL (`navigate|url`), enlaces, atrás/adelante/recargar,
  `target="_blank"`/`window.open` redirigido a la pestaña activa.
- Atajos: `F5` recargar, `F12` DevTools (feature `devtools` activada), `F6`/`Ctrl+L`
  foco en la URL, `Alt+←`/`Alt+→` atrás/adelante, `Ctrl+Tab`, `Ctrl+1/2`.
  En Windows los atajos se capturan con un `keydown` inyectado en el contenido
  (`with_initialization_script` + `window.ipc.postMessage`) porque el HWND de WebView2
  no siempre entrega el teclado al bucle de `tao`; además `tao` atiende los eventos
  que sí le llegan cuando la ventana tiene foco.
- **Perfil en carpeta temporal**: `%TEMP%\jupiter-wry-poc-profile` (o `--profile DIR`),
  pasado a `WebContext::new(Some(dir))` para cookies, caché, storage, etc.
- `--smoke` (o `WRY_POC_AUTOCLOSE_MS=ms`) autocierra la ventana tras un tiempo para
  medir arranque/cierre sin dejar procesos abiertos.

## Requisitos

### Windows (probado)

- Windows 10/11 x64.
- Rust estable con soporte de edición 2024 (probado con `rustc 1.100.1` / `cargo 1.100.1`).
- MSVC Build Tools (C++ x64) — el repo ya los usa vía `scripts\build.cmd`.
- **WebView2 Runtime** (Evergreen). Viene preinstalado en Windows 11 y en la mayoría
  de Windows 10 actualizados; si falta, se instala con el bootstrapper de Microsoft
  (o se distribuye el Fixed Version Runtime, ~100+ MB).
- No hace falta CEF, CMake ni Ninja.

### Linux (camino preparado, pendiente de validar en una máquina Linux)

- Rust estable, `pkg-config`, `build-essential`, `libgtk-3-dev` (gtk 0.19) y
  `libwebkit2gtk-4.1-dev` (webkit2gtk 3.x; en Debian/Ubuntu el paquete de desarrollo
  que trae `webkit2gtk-4.1.pc`).
- Lista habitual de Tauri v2 (por si `webkit2gtk-sys` pide más):
  `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`
- `wry` en Linux usa GTK 3 + WebKitGTK; el runtime (`libwebkit2gtk-4.1-0`) suele estar
  instalado en escritorios, pero la app depende de esa versión concreta.
- Para compilar con `cargo` del repo en Linux: `scripts\build.sh` es para CEF; aquí
  basta `cargo build --release --manifest-path experiments/wry-poc/Cargo.toml`
  (o `cargo build --release` dentro de `experiments/wry-poc`).

## Compilar y ejecutar

Desde la raíz del worktree (`...\jupiter-rs-experiments\wry`):

```powershell
# Windows: usa MSVC + cargo del entorno. Limitar jobs para no cargar la PC (16 GB).
$env:CARGO_BUILD_JOBS = "2"
cmd /c "scripts\build.cmd build --release --manifest-path experiments\wry-poc\Cargo.toml"
```

Salida: `experiments\wry-poc\target\release\jupiter-wry-poc.exe` (~557 KB).

```powershell
# Página de inicio interna (2 pestañas, perfil temporal)
experiments\wry-poc\target\release\jupiter-wry-poc.exe

# Abrir una URL en la pestaña 1
experiments\wry-poc\target\release\jupiter-wry-poc.exe https://example.com

# Smoke test: autocierra a los 3,8 s e imprime tiempos por stderr
experiments\wry-poc\target\release\jupiter-wry-poc.exe --smoke
$env:WRY_POC_AUTOCLOSE_MS = "2500"; $env:WRY_POC_TAB2 = "https://www.wikipedia.org"
experiments\wry-poc\target\release\jupiter-wry-poc.exe --profile "$env:TEMP\mi-perfil-poc"
```

En Linux (pendiente de validar):

```bash
cd experiments/wry-poc
cargo build --release
./target/release/jupiter-wry-poc --smoke
./target/release/jupiter-wry-poc https://example.com
```

> La consola queda visible en release a propósito (no se puso `windows_subsystem = "windows"`)
> para ver los tiempos de `--smoke`; en una app real se ocultaría.

## Estructura

```
experiments/wry-poc/
├── Cargo.toml          # crate propio ([workspace] propio), wry 0.58 + tao 0.38, gtk 0.19 solo en Linux
├── Cargo.lock          # versiones resueltas (wry 0.58.2, tao 0.38.0, webkit2gtk 3.1.0…)
├── src/main.rs         # ventana tao, 3 WebViews, IPC, atajos, layout y resize
├── src/chrome.html     # barra HTML: pestañas, URL, botones (habla por window.ipc)
├── src/start.html      # página de inicio interna
├── docs/captura-windows.png
├── README.md
└── REPORT.md           # resultados medidos, comparación y recomendación
```

## Cómo se haría multipestaña (y qué falta para un navegador real)

Lo que hace la PoC: **una WebView hija por pestaña**, todas creadas con el mismo
`WebContext` y reposicionadas con `set_bounds` en cada `Resized`; la activa es visible
y las demás `set_visible(false)`. El `chrome.html` es otra WebView fija arriba que
manda órdenes por IPC (`navigate|…`, `tab|0`, `reload`, `devtools`…) y se actualiza
desde Rust con `evaluate_script("window.setChrome(…)")`.

Para convertirlo en navegador completo faltaría:

- **Barra nativa de verdad**: `tao` solo da ventana + eventos, no widgets. Opciones:
  (a) barra HTML como aquí (es lo que hace Tauri, con su webview de chrome);
  (b) widgets nativos por SO (Win32/WebView2 en Windows y GTK en Linux, dos códigos);
  (c) toolkit Rust (egui/iced/slint) pintado encima o alrededor; en Linux además
  `build_gtk` obliga a convivir con GTK.
- **Ciclo de vida de pestañas**: crear/cerrar dinámicamente, `set_bounds`, foco,
  restaurar sesión, memoria por pestaña (ocultar no libera; habría que destruir la
  WebView y recrearla, tipo Memory Saver).
- **Descargas, permisos, autofill, contraseñas, hallazgos en página, historial**:
  `wry` expone hooks básicos (`with_download_*`, `with_permission_handler`,
  `with_navigation_handler`, `with_ipc_handler`), pero muchas cosas de navegador
  (bloqueo de red/adblock, DRM, extensiones, zoom por sitio…) no están o son
  específicas de cada motor.
- **Interceptación de red para Escudos/adblock**: `wry` no da un `RequestHandler`
  genérico estilo CEF; en Windows habría que bajar a `webview2-com`
  (`WebResourceRequested`) y en Linux a WebKitGTK (user content filters / WebExtension),
  con dos implementaciones distintas.
- **Empaquetado**: en Windows el `.exe` es diminuto pero depende de WebView2 Runtime;
  en Linux hay que depender de `libwebkit2gtk-4.1-0` y GTK 3 del sistema (no es
  autocontenido como el runtime CEF).
