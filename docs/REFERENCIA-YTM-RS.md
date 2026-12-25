# Referencia externa: ytm-rs (Aeri) y Sculta

Notas de lectura de dos proyectos Rust ajenos que sirven como inspiración de producto, empaquetado
y diseño. **Ninguno se copia al repo**: ambos son GPL-3.0 y `jupiter-rs` se publica bajo la
**Jupiter Rust Attribution License 1.0** (atribución visible obligatoria; ver `LICENSE` y
`THIRD-PARTY-NOTICES.md`); por tanto aquí solo se recogen ideas,
patrones y mediciones propias. Cualquier dependencia que se añada debe entrar con su licencia
compatible y justificada (p. ej. `winresource`, MIT/Apache-2.0).

## ytm-rs / Aeri (`grapedjuice/ytm-rs`, GPL-3.0-only)

App nativa de YouTube Music en Rust (~5,3k estrellas en dic-2026, v0.5.0 en `main`, 1.051
commits). Clonado en `%TEMP%\opencode\refs\ytm-rs` solo para lectura (commit `a967719`).

### Cómo está construida (lo que nos interesa)

- **UI**: `eframe` + `egui 0.37` sobre OpenGL (con renderer `wgpu` opt-in). Todo se dibuja en un
  proceso; no hay navegador embebido para la interfaz. `src/ui/` son ~40 módulos grandes
  (`shell.rs`, `widgets.rs`, `pages.rs`, `theme_store.rs`, `titlebar.rs`, `palette.rs`, etc.).
- **Audio**: `rodio` + `symphonia` (AAC/FLAC/MP3/Opus/WAV), `rubato`, `openh264`; hilos de audio a
  prioridad del sistema (`cpal realtime` en Windows).
- **Red/datos**: `tokio` + `reqwest` (InnerTube de YouTube Music, letras, Last.fm, etc.),
  `rusqlite` embebido (historial), `rquickjs`, `serde_json`.
- **Rendimiento**: ~130 MB de RAM reproduciendo; **0 fps dibujados en reposo** con
  `ctx.request_repaint_after(...)` (pacing de 4/10/30/60 fps según lo que se mueve y pausa total
  con ventana minimizada/oculta/tapada); en Windows `occluded.rs` mira las ventanas encima cada
  ~1 s porque el SO no avisa la oclusión. En Linux glibc fija `M_ARENA_MAX=2` y
  `M_MMAP_THRESHOLD_=128 KiB` con `mallopt` y lanza `malloc_trim(0)` cada 180 s en un hilo para
  devolver memoria tras picos.
- **Build/empaquetado Windows** (`build.rs`, `installer/ytm-rs.iss`, `.github/workflows/release.yml`):
  `winresource 0.1.31` incrusta icono `.ico`, metadatos (`ProductName`, `FileDescription`) y un
  manifest con **`SegmentHeap`**; `windows_subsystem = "windows"` evita consola; instalador Inno
  Setup por usuario (sin UAC por defecto, `lzma2/ultra`, desinstalador, protocolo URL, autoarranque
  opcional); release multi-OS (Windows x64/ARM64, Linux `.deb`/`.rpm`/AppImage/tarball, macOS DMG)
  y canal nightly.
- **Actualizador (`src/update.rs`)**: consulta GitHub Releases (API, 60 req/h sin token),
  descarga en segundo plano con verificación **SHA-256** del asset, canales stable/nightly, notas
  de release por versión, instalador Inno o zip portable (`portable.txt`), y para reemplazarse
  usa una copia `update.exe --apply-update --after=<pid>` que espera al proceso viejo y cambia el
  archivo; los paquetes gestionados por el sistema (`.deb`/`.rpm`/Arch/Flatpak) no se
  auto-reemplazan.
- **Instancia única y enlaces**: `src/deeplink.rs` reenvía enlaces por named pipe
  (`\\.\pipe\ytm-rs-...`) en Windows o Unix socket a la instancia en marcha y si no arranca una.
- **Temas**: 30 presets JSON embebidos desde `assets/themes/presets/*.json` en `build.rs`
  (`include_str!`), con miniaturas `covers/*.jpg`; `theme.conf` del usuario puede sobrescribir
  colores; soporte claro/oscuro y acento del sistema.
- **Internacionalización**: `fluent-templates` + `locales/<idioma>/*.ftl` + `sys-locale` (21
  idiomas), macro `tr!`; el idioma se fija al arrancar.
- **Secretos**: `keyring` (Credential Manager en Windows, Keychain, Secret Service) con fallback a
  archivo del usuario y DPAPI en Windows (`src/vault.rs`).
- **Login de terceros** con webview del sistema (`wry`/WebView2/WKWebView/WebKitGTK) en **proceso
  hijo** (`--login <dir>`) para que al terminar se libere toda la memoria y no choquen dos event
  loops en un proceso.
- **Calidad**: `AGENTS.md` exige `cargo test --locked` y `cargo clippy --locked --all-targets -- -D
  warnings` antes de PR; CI en Windows/Ubuntu/macOS; plantillas de PR/issue, labeler automático y
  comprobación de tamaño de PR.

### Qué adoptamos ya (PR #58)

- `build.rs` con `winresource` (target-specific build-dependency en Windows):
  - icono propio `assets/icon.ico` en el ejecutable (Explorer, taskbar, alt-tab);
  - `ProductName`/`FileDescription` = `Jupiter Rust`;
  - manifest con **`SegmentHeap`** (también aplica a los procesos hijo de CEF, que usan el mismo
    ejecutable).
- `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` en `src/main.rs`: sin
  ventana de consola en release (verificado: PE subsystem = 2 GUI).
- Icono 3D propio diseñado con Sculta (ver siguiente sección), generado por
  `scripts/make-icon.ps1` y documentado para regenerarlo.
- Medición Windows/Victus del `SegmentHeap` (escenario: nueva pestaña + 3 webs de fondo tras 15 s,
  ventana de 10 s, 2 repeticiones, mismo equipo):

  | Estado | Procesos | Working set | Privada | CPU (% total, 12 hilos) |
  |---|---:|---:|---:|---:|
  | Antes | 8 | 698 / 714 MiB (media 706) | 429 / 460 MiB (media 444,5) | 0,08 / 0,27 % |
  | Después | 8 | 682 / 679 MiB (media 680,5) | 415 / 416 MiB (media 415,5) | 0,25 / 0,07 % |

  → **−25,5 MiB WS (−3,6 %)** y **−29 MiB privada (−6,5 %)** de media, sin cambiar procesos ni
  CPU apreciable. Salvedad: el contenido exacto de las webs varía entre corridas; la dirección de
  la mejora es consistente en ambas repeticiones y encaja con el comportamiento documentado de
  `SegmentHeap`.

### Qué nos sirve para próximos bloques (no hecho aún)

| Idea de ytm-rs | Aplicación en Jupiter Rust | Prioridad |
|---|---|---|
| Actualizador GitHub Releases + SHA-256 + helper `--apply-update` + Inno Setup per-user + portable | Carril 5 «Actualizador e instaladores»; ojo con el peso de CEF (~435 MB, comprimir con LZMA2); respetar paquetes del sistema en Linux | Alta (producto) |
| Instancia única y deep links por named pipe / Unix socket | Abrir enlaces en la instancia en marcha (`jupiter-rs <url>`), base para «navegador por defecto» y restaurar ventana | Media |
| Temas como presets JSON embebidos + override de usuario | Externalizar `page_theme`/acentos/fondos a `assets/themes/*.json` + `theme.conf`; `build.rs` con `include_str!` (contenido propio, no copiar sus JSON) | Media |
| i18n con Fluent (`locales/*.ftl`, `tr!`, `sys-locale`) | Internacionalizar UI nativa y páginas internas si se quiere salir del español | Baja/media |
| Tray, atajos globales, controles de medios (souvlaki/SMTC/MPRIS), evitar dormir pantalla | Producto escritorio; el pin de pestaña y Memory Saver ya cubren lo básico de pestaña | Baja |
| `mallopt` + `malloc_trim` periódico (Linux glibc) | Posible ajuste para el proceso Rust y/o procesos CEF en Linux; requiere medir en VM Linux antes | Baja (medir) |
| Pacing de animaciones / pausa con ventana oculta | CEF gobierna el paint; las páginas internas ya pausan reloj/sonidos al ocultarse. Mantener como criterio al añadir animaciones | Criterio |
| Login en webview hijo + `wry` | No aplica como backend (Jupiter ya es navegador); sí la lección de usar proceso hijo para tareas pesadas | No aplica |
| `keyring`/DPAPI para secretos | Solo si se añade cuenta/sync; las cookies las guarda el perfil CEF | Futuro |
| CI con clippy `-D warnings` + tests multi-OS | Hecho en PR #118: CI Windows MSVC + Linux x64 con tests/build y clippy `-D warnings`; acciones actualizadas a checkout/upload-artifact v7 | Hecho |

### Estado de adopción (actualizado 2026-12-21)

- **Perfil aislado / portable**: hecho en PR #60 (`4de0b9c`).
- **Instancia única / URLs por argv**: hecho en PR #61 (`b0565a9`, named pipe por perfil en
  Windows; falta socket Unix para paridad Linux).
- **Tema personalizable**: `theme.conf` hecho en PR #63 (`7465a42`) y **presets JSON
  embebidos** hechos en PR #76 (`545f9be`: 10 presets propios, `theme_preset` en
  `config.txt`, tarjeta en Ajustes, precedencia `theme.conf` > preset > base). **Miniaturas
  ricas** en PR #117: vista previa CSS de ventana/página por preset (barra, título, líneas y
  botón con sus colores reales, también en presets claros), sin `covers/*.jpg` ni peso extra;
  misma técnica de `covers` de ytm-rs, resuelta con CSS puro.
- **Actualizador/instalador e i18n**: hechos en `master` (actualizador nativo PR #69/#75,
  instalador Inno Setup PR #68/#77, release automática PR #90, release v0.2.0 PR #94; i18n
  es/en/ru completo PR #98–#115). **CI clippy `-D warnings`**: hecho en PR #118 (0 avisos en
  todo el workspace y actualización de `actions/checkout`/`upload-artifact` a v7).
  **Tray/hotkeys/medios**: pendientes en la tabla.

### Qué no conviene adoptar

- **egui/OpenGL como UI del `master`**: nosotros necesitamos motor web completo (CEF); ya medimos
  egui + CEF OSR y salió peor en RAM/CPU 4K que CEF Views (ver `docs/UI-EGUI.md`).
- **Backend InnerTube propio**: ytm-rs es un cliente de un solo servicio; Jupiter es un navegador
  general.
- **Su código**: GPL-3.0-only. Solo ideas y, si se añade, dependencias con licencia propia.

## Sculta (`wrong-nebula/sculta`, GPL-3.0-or-later)

Motor de modelado 3D headless en Rust puro (~1,7 MB nativo / ~0,8 MB WASM), con lenguaje
declarativo `Sculta-Pipe`, booleans estrictos, renderizador de estudio por software (sin GPU) y
export a `.png`/`.svg`/`.glb`/etc. Se usó **como herramienta de diseño**, no como dependencia de
Jupiter.

- Diseño del icono: `assets/icon.sculta` (esfera cálida con bandas finas y anillo orbital dorado;
  6 piezas watertight, `WT=ok NM=0`).
- Render transparente 512 px sin etiquetas con la API JS (`exportViewPngBytes({ view: "iso",
  transparent: true, labels: false })`): `scripts/render-icon-sculta.mjs` →
  `assets/icon-source.png` (requiere `npm install --no-save sculta-3d`, Node 18+).
- Empaquetado a `.ico` multiescala (16–256) y `assets/icon.png` (256): `scripts/make-icon.ps1`
  recorta el alfa, centra con margen y escribe DIB 32 bpp para 16–128 y PNG para 256. Si no hay
  `icon-source.png`, el script dibuja el orbe cálido 2D de respaldo.
- El render CLI de Sculta sirve para iterar rápido (`npx -y -p sculta-3d sculta render --scene
  --view iso --size 512 --out preview.png assets/icon.sculta`), pero deja fondo gris y etiqueta
  «ISO»; para el icono final conviene la API JS transparente.

## Madify (madriztra/Madify + madriztra/Madify-Source, MIT) — shell Rust + WebView2

Revisado el 2026-12-22 por recomendación de Gabriel. Datos públicos de GitHub:

- `madriztra/Madify` es el repo de **releases/README/CHANGELOG**, no de código (`language: null`,
  sin licencia, ~307★, creado el 21-dic-2026); publica `Madify-Setup.exe` (~1,5 MB) y anuncia
  «written in Rust, under 1 MB». El código real está en `madriztra/Madify-Source` (**MIT**, Rust
  ~434 KB + PowerShell de build, `webview2-com 0.39` + `windows 0.62`).
- **La trampa**: el tamaño mínimo es porque **no embute motor web**: las páginas las renderiza
  **Microsoft WebView2 (Chromium del sistema, ya incluido en Windows 11)**; la app nativa
  (ventana, pestañas, menús, ajustes, inicio) es Rust con Win32 + GDI+ dibujada a mano (~1,4 MB).
  Es Windows 10/11 only y depende del runtime Edge WebView2. No es un motor propio ni CEF/Servo.
- **Relación con Jupiter**: es el mismo stack de nuestra PoC `experiments/webview2-windows`
  (`webview2-com` + `windows`), pero llevado a producto Windows-only; nuestra PoC ya midió más
  RAM/procesos y +75 % CPU en 4K que CEF, así que **no se cambia de motor** ni se prueba como
  backend. La sesión Linux no lo tenía anotado; queda aquí y en `docs/historial/PLAN-EJECUCION-2026-12.md`
  (carril 6).
- **Ideas aprovechables** (sin copiar su código, aunque sea MIT): extensiones CRX3 de Chrome Web
  Store sobre WebView2 (`src/crx.rs`, `src/ext.rs`), updater con SHA-256 (`src/update.rs`),
  DNS cifrado/DoH, pestañas privadas temporizadas, reader mode, pestañas verticales/grupos,
  importar marcadores, 4 idiomas con tabla `lang.txt`. Varias ya tienen equivalente en CEF/CEF
  Views (updater, importar marcadores, temas); las de extensiones/reader mode/verticales son
  ideas de producto a futuro.
