# Jupiter Wry PoC (`experiments/wry-poc`)

PoC experimental y **crate independiente** (no pertenece al workspace de `jupiter-rs`)
para evaluar `wry` + `tao` como alternativa ligera a CEF en Jupiter, con modo de
medición de **N pestañas**, memoria por procesos y **descarte de pestañas ocultas**.

- **Windows**: `wry` monta **WebView2** (Chromium/Edge del sistema) como webview hijo
  (`build_as_child`) dentro de una ventana nativa de `tao` (Win32).
- **Linux**: `wry` monta **WebKitGTK** (`build_gtk`) sobre un `gtk::Fixed` dentro de la
  ventana GTK de `tao` (X11 y Wayland). **Compilado y medido en Linux Mint 22.2**
  (2026-12-24, WebKitGTK 2.52.6 + GTK 3.24.41, Xvfb/llvmpipe): `hide` vs `discard` con
  1/3/5 pestañas, `example.com`, `--cycle-tabs` y cierre limpio; ver
  [`REPORT.md`](REPORT.md) §6. Sigue siendo un laboratorio (sin DRM/EME, sin adblock
  propio, sin UI CEF Views).
- **Tauri** va una capa por encima de `wry` (CLI, IPC tipado, plugins, bundler,
  empaquetado, menús/tray/diálogos); aquí se usa `wry` directo para medir la base.

![Captura en Windows con 5 pestañas](docs/captura-windows.png)

## Qué demuestra

- Ventana nativa `tao` (1100×740 lógica, se adapta a DPI y resize).
- **Una WebView hija por pestaña** más una WebView fija arriba para la barra
  (`src/chrome.html` + `src/chrome.js`), todas en el mismo `WebContext`.
- **N pestañas** (`--tabs 1|3|5|…|9`) con páginas locales deterministas
  (`fixture_html()`, 500 tarjetas, sin red) o una URL; barra con pestañas dinámicas
  y cambio con clic, `Ctrl+Tab` (cicla) o `Ctrl+1`…`Ctrl+9`.
- **Dos políticas de pestaña oculta**:
  - `--policy hide` (defecto): `set_visible(false)`; la WebView sigue viva y gasta RAM.
  - `--policy discard`: al ocultar una pestaña se **destruye su WebView** (`drop`) y se
    **recrea** al volver a ella (modelo Memory Saver). El descarte inicial de las
    pestañas ocultas ocurre a los ~1,6 s (`--discard-delay-ms`).
  - `--cycle-tabs` recorre automáticamente todas las pestañas para validar el
    descarte + recreación (los logs dicen `descartada` / `recreada`).
- Navegación real: barra de URL, enlaces, atrás/adelante/recargar,
  `target="_blank"`/`window.open` redirigido a la pestaña activa.
- Atajos: `F5`, `F12` DevTools (feature `devtools`), `F6`/`Ctrl+L` foco URL,
  `Alt+←`/`Alt+→`, `Ctrl+Tab`, `Ctrl+1..9`. En Windows se capturan en el contenido con
  un `keydown` inyectado por `with_initialization_script` + IPC (el HWND de WebView2 no
  siempre entrega el teclado al bucle de `tao`).
- **Perfil en carpeta temporal**: `%TEMP%\jupiter-wry-poc-profile` (o `--profile DIR`),
  pasado a `WebContext::new(Some(dir))`.
- `--smoke` / `--close-after-ms N` / `WRY_POC_AUTOCLOSE_MS` autocierran para medir
  arranque, memoria y cierre sin dejar procesos abiertos.
- `scripts/medir-memoria.ps1`: lanza la PoC con N pestañas/política y mide el árbol de
  procesos (Working Set, privado, nº de `msedgewebview2.exe`, restos).

## Requisitos

### Windows (probado)

- Windows 10/11 x64.
- Rust estable con edición 2024 (probado con `rustc 1.100.1` / `cargo 1.100.1`).
- MSVC Build Tools (C++ x64) — vía `scripts\build.cmd`.
- **WebView2 Runtime** (Evergreen). Viene en Windows 11 y en la mayoría de Windows 10
  actualizados; si falta, bootstrapper de Microsoft (o Fixed Version Runtime, ~100+ MB).
- No hace falta CEF, CMake ni Ninja.

### Linux (validado en Xvfb el 2026-12-24)

- Rust estable, `pkg-config`, `build-essential`, `libgtk-3-dev` (gtk 0.19) y
  `libwebkit2gtk-4.1-dev` (webkit2gtk 3.x).
- Lista habitual de Tauri v2 (por si `webkit2gtk-sys` pide más):
  `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`
- En Linux la app depende del runtime del sistema (`libwebkit2gtk-4.1-0` + GTK 3);
  no es autocontenida como el runtime CEF.
- En este entorno sin `sudo` se compiló con un sysroot local de headers `.deb`
  (ver `REPORT.md` §6); en una máquina normal basta con los paquetes `-dev` de arriba.
  Para ejecutar sin sandbox (contenedor/Xvfb): `WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1`.

## Compilar y ejecutar

Desde la raíz del worktree (`...\jupiter-rs-experiments\wry`):

```powershell
# Windows: MSVC + cargo del entorno. Limitar jobs para no cargar la PC (16 GB).
$env:CARGO_BUILD_JOBS = "2"
cmd /c "scripts\build.cmd build --release --manifest-path experiments\wry-poc\Cargo.toml"
```

Salida: `experiments\wry-poc\target\release\jupiter-wry-poc.exe` (~557 KB).

```powershell
# Página de inicio interna (2 pestañas, perfil temporal)
experiments\wry-poc\target\release\jupiter-wry-poc.exe

# Abrir una URL en la pestaña 1
experiments\wry-poc\target\release\jupiter-wry-poc.exe https://example.com

# Medición con N pestañas fixture (política hide o discard)
experiments\wry-poc\target\release\jupiter-wry-poc.exe --tabs 5 --policy hide --close-after-ms 5200
experiments\wry-poc\target\release\jupiter-wry-poc.exe --tabs 5 --policy discard --close-after-ms 5200
experiments\wry-poc\target\release\jupiter-wry-poc.exe --tabs 5 --policy discard --cycle-tabs --close-after-ms 8000

# Memoria del árbol de procesos (Windows): 1/3/5 pestañas, hide/discard
powershell -NoProfile -ExecutionPolicy Bypass -File experiments\wry-poc\scripts\medir-memoria.ps1 -Tabs 5 -Policy discard -SampleMs 4200 -CloseMs 5200
```

En Linux (validado en Xvfb; binario release 923 504 B):

```bash
cd experiments/wry-poc
cargo build --release --locked
./target/release/jupiter-wry-poc --tabs 3 --policy discard --close-after-ms 4000
./target/release/jupiter-wry-poc https://example.com --close-after-ms 5000
# Medición de RAM/CPU con 1/3/5 pestañas y hide/discard (necesita Xvfb + xdpyinfo):
python3 scripts/medir-memoria-linux.py
```

> La consola queda visible en release a propósito (no se puso `windows_subsystem = "windows"`)
> para ver los tiempos y logs; en una app real se ocultaría.

## Estructura

```
experiments/wry-poc/
├── Cargo.toml          # crate propio ([workspace] propio), wry 0.58 + tao 0.38, gtk 0.19 solo en Linux
├── Cargo.lock          # versiones resueltas (wry 0.58.2, tao 0.38.0, webkit2gtk 3.1.0…)
├── src/main.rs         # ventana tao, N WebViews, cola de comandos, discard/recreate, atajos, resize
├── src/chrome.html     # barra HTML: estructura y estilos (sin JS inline)
├── src/chrome.js       # lógica de la barra, inyectada con with_initialization_script
├── src/start.html      # página de inicio interna
├── scripts/medir-memoria.ps1  # medición de procesos/RAM por N pestañas y política (Windows)
├── scripts/medir-memoria-linux.py  # lo mismo en Linux (Xvfb/WebKitGTK, smaps_rollup)
├── docs/captura-windows.png   # captura con 5 pestañas fixture
├── README.md
└── REPORT.md           # resultados medidos, descarte/recreación, Tauri y recomendación
```

## Cómo se haría multipestaña (y qué falta para un navegador real)

Lo que hace la PoC: **una WebView hija por pestaña** en el mismo `WebContext`,
reposicionadas con `set_bounds` en cada `Resized`. En `hide` la inactiva queda con
`set_visible(false)`; en `discard` se hace `drop` de la WebView inactiva y, al activar
la pestaña, se crea una nueva con `with_html`/`with_url` y el spec guardado.

Los callbacks de WebView (IPC, título, carga) **no crean ni destruyen WebViews
directamente**: encolan comandos y despiertan el bucle de `tao` con un `UserEvent`;
allí, con acceso a `Window`, `Mount`, `WebContext` y al proxy del bucle, se procesan
`switch_tab`, descarte y recreación. Así se evita destruir una WebView dentro de su
propio callback COM (Windows).

Hallazgo de implementación: en Windows, una página cargada con `with_html`
(WebView2 `NavigateToString`) **no ejecuta sus `<script>` inline**; los scripts de
inicialización (`with_initialization_script`) sí. Por eso la lógica de la barra está en
`src/chrome.js` inyectado como initialization script, no dentro de `chrome.html`.

Para un navegador completo faltaría:

- **Barra nativa de verdad**: `tao` solo da ventana + eventos, no widgets. Opciones:
  barra HTML como aquí (es lo que hace Tauri); widgets Win32/GTK por SO; o toolkit
  Rust (egui/iced/slint) alrededor; en Linux `build_gtk` obliga a convivir con GTK.
- **Ciclo de vida de pestañas**: crear/cerrar dinámicamente, restaurar sesión,
  memoria por pestaña (en `discard` se pierde el estado JS y el scroll; habría que
  guardar snapshot/throttle como hace Memory Saver).
- **Descargas, permisos, autofill, contraseñas, historial**: `wry` expone hooks
  básicos (`with_download_*`, `with_permission_handler`, `with_navigation_handler`,
  `with_ipc_handler`), no todo lo de un navegador.
- **Interceptación de red para Escudos/adblock**: `wry` no da un `RequestHandler`
  genérico estilo CEF; en Windows habría que bajar a `webview2-com`
  (`WebResourceRequested`) y en Linux a WebKitGTK (user content filters/WebExtension):
  dos implementaciones.
- **Empaquetado**: exe diminuto en Windows pero dependiente de WebView2 Runtime; en
  Linux dependiente de WebKitGTK/GTK3 del sistema.
