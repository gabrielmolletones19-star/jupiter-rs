# Jupiter Rust (prototipo)

Prototipo de **Jupiter** (el navegador de `mi-navegador/`, hoy Electron + React) reescrito como
**shell en Rust + CEF (Chromium Embedded Framework)**. Empezó como fase 1 (validar la arquitectura)
y sigue con las metas de producto: **poco uso de RAM, rendimiento optimizado en Rust, compatible
para un usuario promedio y con adblock (incluido YouTube)**.

> No es todavía un reemplazo completo de Jupiter (faltan extensiones, actualizador, etc.). Ver
> [Qué falta](#qué-falta--siguientes-fases).

## Qué hace

- **Ventana CEF Views**: arriba la interfaz (React) y abajo la pestaña activa.
- **Pestañas**: crear, cambiar y cerrar; cada pestaña es un `BrowserView`. Los popups y enlaces
  `target="_blank"` se abren como pestaña nueva.
- **Barra de direcciones**: navega a URLs (añade `https://` si falta) o busca en Google si no
  parece una URL; se sincroniza con la pestaña activa; atrás / adelante / recargar.
- **Escudos** con [`adblock-rust`](https://github.com/brave/adblock-rust):
  - Listas: **EasyList + EasyPrivacy + filtros de uBlock Origin + quick-fixes de uBO** (se descargan
    en segundo plano y se cachean 7 días en `%LOCALAPPDATA%\JupiterRust\lists-v2.txt`; al arrancar
    hay una lista básica integrada en `resources/filters.txt` como respaldo).
  - **Bloqueo de anuncios de YouTube** (`src/youtube.rs`): EasyList no basta porque YouTube sirve
    los anuncios de vídeo desde su propio dominio. Al crearse el contexto V8 de `youtube.com`
    (antes de los scripts de la página) se inyecta un script que poda `adPlacements`, `playerAds`,
    `adSlots`, etc. de `ytInitialPlayerResponse`/`ytInitialData`, `JSON.parse` y las respuestas
    `fetch` de `/youtubei/v1/*`, y oculta los huecos de anuncios con CSS.
  - Contador de bloqueos, interruptor global y panel.
- **Rendimiento / RAM** (ver [Rendimiento y YouTube](#rendimiento-y-youtube)):
  - `--disable-direct-composition` por defecto (workaround del crash del proceso GPU de
    Chromium 158 en la GPU AMD de esta PC; con el flag el GPU vive y decodifica por hardware).
  - Features desactivadas: `SpareRendererForSitePerProcess` (sin renderer de repuesto),
    `AudioServiceOutOfProcess` (audio dentro del proceso browser: un utility menos).
  - Switches: `disable-background-networking`, `disable-component-update`, `disable-sync`,
    `no-pings`.
- **UI React** propia y liviana (`ui/`) con el aire visual de Jupiter.
- **CDP** opcional en el puerto 9222 (`JUPITER_CDP_PORT`, `0` lo apaga) y prueba de humo en
  `scripts/smoke-test.mjs`.

## Rendimiento y YouTube

Mediciones en esta PC (build `--release`, working set sumado de todos los procesos `jupiter-rs.exe`):

| Escenario | Procesos | Working set | Notas |
|---|---|---|---|
| Reposo, `example.com` (fase 1, sin tuning) | 9 | ~510 MB | Incluye UI renderer, renderer spare y 4 utility |
| Reposo, `example.com` (fase 2, con tuning) | 6 | ~393 MB | 2 renderers (UI + pestaña) y 2 utility |
| YouTube 1080p AV1 | 10* | ~1,23 GB* | *Medido antes de desactivar el renderer spare; 0 frames perdidos de 2061, CPU ~0,78 de un núcleo (renderer + GPU) |
| YouTube 4K AV1 (calidad puesta a mano en 4K) | 8 | ~1,58 GB | GPU ~747 MB y renderer ~449 MB por buffers del decodificador 4K; 2 frames perdidos de 172 al arrancar y luego 0; AV1 4K + Opus |

Notas:

- El grueso de la RAM en YouTube es Chromium (renderer del sitio + buffers del GPU), no el shell
  Rust. El shell pesa ~115 MB (proceso browser) y la UI React ~67–75 MB (renderer propio).
- **GPU**: sin `--disable-direct-composition`, el proceso GPU se caía en bucle al arrancar
  (`AMD VideoProcessorGetOutputExtension failed` → `GPU process exited unexpectedly`) y
  `mediaCapabilities` degradaba los códecs. Con el flag el GPU aguanta y el vídeo 4K AV1 va con
  decodificación acelerada y sin caídas de frames.
- **Anuncios de YouTube (prueba A/B)**: sin el script, el mismo vídeo servía un anuncio de 60 s
  (`adPlacements=1`, `playerAds=1`, clase `ad-showing`); con el script inyectado desde la app,
  `adPlacements=0`, `playerAds=0` y el vídeo principal (213 s) arranca de una. Es un parche
  best-effort: si YouTube cambia su reproductor habrá que actualizarlo.
- Para bajar aún más la RAM: sustituir la UI React por interfaz nativa (elimina el renderer de la
  UI, ~70 MB) y dormir pestañas de fondo (Memory Saver propio).

## Compatibilidad y motores: lo que hay que decidir

- **Firefox/Gecko no se puede embeber**: Mozilla no mantiene API de embedding para terceros;
  Firefox usa Rust por dentro (Stylo, WebRender) pero no se deja meter en otra app. Un fork de
  Firefox sería C++/JS, no un shell Rust.
- **Servo/Verso** siguen experimentales (compatibilidad web incompleta, sin extensiones ni
  ecosistema de bloqueadores). No sirven para un navegador de uso diario todavía.
- **Chromium es el único motor realista** para compatibilidad + adblock. Opciones:
  1. **CEF** (lo que usa este prototipo): multiplataforma, control total del shell, extensiones
     parciales. **Problema encontrado:** el build oficial de CEF 158 **no trae códecs propietarios**
     (H.264/AAC): `canPlayType('video/mp4; codecs="avc1..."')` y `audio/mp4; mp4a.40.2` devuelven
     vacío; VP9, AV1, Opus y MP3 sí funcionan (por eso YouTube va perfecto, pero muchos MP4 de
     X/Instagram/noticias no se reproducirán). Salidas: build de CEF con códecs propietarios
     (compilar CEF desde fuente es muy pesado; hay builds de comunidad como `godwinmix-cef`, con
     el riesgo de depender de binarios de terceros).
  2. **WebView2** (runtime de Edge ya instalado en Windows 10/11): trae H.264/AAC, decodificación
     por hardware y runtime compartido (la app pesa poco); a cambio es solo Windows, no soporta
     extensiones de Chrome y el control de pestañas/procesos es más limitado. Se puede interceptar
     red (`WebResourceRequested`) para el adblock.
  3. Aceptar CEF sin H.264/AAC por ahora (YouTube y webs modernas con VP9/AV1 funcionan) y dejar
     la decisión de códecs para cuando se elija backend de distribución.

## Arquitectura

```
Proceso principal (Rust)  ── CEF browser process
└─ Window (CEF Views, BoxLayout vertical, RuntimeStyle::ALLOY)
   ├─ BrowserView 1: interfaz React  (se sirve por HTTP local 127.0.0.1:<puerto>)
   └─ BrowserView N: pestañas de contenido (una visible cada vez; flex)
        ├─ TabRequestHandler → ResourceRequestHandler → adblock-rust (bloquea/CANCEL)
        ├─ TabDisplayHandler / TabLoadHandler → título, URL y estado de carga
        └─ RenderProcessHandler::on_context_created → inyección YouTube (youtube.rs)

IPC interfaz ↔ Rust: CEF Message Router (window.cefQuery, JSON { cmd, ...args })
  - router.rs   : comandos (state, navigate, newTab, closeTab, activateTab, back, forward,
                  reload, toggleShields, setChromeHeight)
  - client.rs   : handlers CEF (clientes, display/lifespan/load/request, delegados, ventana)
  - browser.rs  : ventana, pestañas, navegación
  - shields.rs  : motor de escudos y descarga de listas (EasyList, EasyPrivacy, uBO)
  - youtube.rs  : script de bloqueo de anuncios de YouTube
  - state.rs    : estado compartido (pestañas, ventana, escudos), snapshot JSON y normalización de URLs
  - ui_server.rs: sirve ui/dist embebido (rust-embed) en 127.0.0.1
  - app.rs      : CefApp, handlers de proceso, switches de rendimiento/inestabilidad GPU
```

### Fallos de CEF/cef-rs que salieron al prototipar (para que no vuelvan a morder)

1. **Estilo de ventana**: el estilo `CHROME` de CEF solo permite *una* `BrowserView` por ventana
   (`Cannot add multiple Chrome style BrowserViews`). Para tener interfaz + pestañas en la misma
   ventana hay que usar `RuntimeStyle::ALLOY` en la ventana y en todas las vistas.
2. **El `RenderProcessHandler` de cef-rs es efímero**: CEF lo pide varias veces y el que devuelve
   se destruye al terminar el callback. Si el `RendererSideRouter` del Message Router vive en un
   campo del handler, `cefQuery` deja de responder (el `Weak` interno queda muerto y la llamada
   devuelve `undefined` sin error). El router del renderer va en una **estática del proceso**
   (`RENDER_ROUTER` en `src/app.rs`).
3. **`wrap_window_delegate!`** con `struct X;` (sin campos) genera código que no compila en
   cef-rs 158; usar `struct X {}`.
4. **`ureq` 3** con `default-features = false` necesita la feature `rustls` (con `native-tls`
   compila pero hace panic en `https`). `rust-embed` en debug lee `ui/dist` del disco; en release
   lo embebe en el ejecutable.
5. **`adblock-rust`**: la feature `single-thread` hace que `Engine` no sea `Send + Sync`; hay que
   dejar las features por defecto sin `single-thread` (`embedded-domain-resolver`,
   `full-regex-handling`).
6. **Cierre de ventana**: con `can_close` devolviendo `1` a secas, cerrar la ventana dejaba
   procesos/browsers huérfanos vivos. Hay que cerrar todos los navegadores en `can_close` y, como
   red de seguridad, cerrar lo que quede y llamar `quit_message_loop()` en `on_window_destroyed`.
7. **GPU AMD + DirectComposition (Chromium 158)**: el proceso GPU moría en bucle con
   `AMD VideoProcessorGetOutputExtension failed (0x80070057)`; `--disable-direct-composition` lo
   evita y mantiene la decodificación por hardware.
8. **Códecs**: el build estándar de CEF no incluye H.264/AAC (ver [Compatibilidad](#compatibilidad-y-motores-lo-que-hay-que-decidir)).
9. **Anuncios de YouTube**: están en el mismo dominio que el vídeo; el bloqueo por red no los quita
   (solo bloquea scripts/telemetría). Hace falta la inyección temprana en el renderer.

## Requisitos (Windows)

- **Rust** stable MSVC (`rustup`, toolchain `x86_64-pc-windows-msvc`).
- **Visual Studio Build Tools 2022** con el workload **C++ (VCTools)** y recomendados (MSVC,
  Windows SDK, CMake tools). `scripts\build.cmd` lo localiza con `vswhere` y carga `VsDevCmd`.
- **CMake** y **Ninja** en el `PATH`. En esta PC quedaron portables en
  `%LOCALAPPDATA%\Programs\cef-tools\` (el script los añade solo).
- **Node.js 22+** para compilar la interfaz (`ui/`).
- La primera compilación descarga **CEF 158.1.1** (~1 GB descomprimido, lo hace `cef-dll-sys`) y
  compila el wrapper C++: unos 5–6 minutos en esta PC. Después las compilaciones son de segundos.

## Compilar y ejecutar

```powershell
# 1. Interfaz (una vez, o tras cambiar ui/)
cd ui
npm install
npm run build

# 2. Navegador
cd ..
scripts\build.cmd build              # debug -> target\debug\jupiter-rs.exe
scripts\build.cmd build --release    # release -> target\release\jupiter-rs.exe (UI embebida)
.\target\release\jupiter-rs.exe
```

`scripts\build.cmd` es un envoltorio de `cargo` que carga el entorno de Visual Studio y añade
CMake/Ninja/Rust al `PATH`; acepta los mismos subcomandos (`build`, `clean`, `check`...).

Antes de recompilar en release hay que **cerrar la app** (Windows no deja reemplazar el `.exe` en
uso). Para probar el ejecutable en otra carpeta/PC hay que llevarse `jupiter-rs.exe` **junto con**
los archivos de runtime que CEF deja en `target\release\` (`libcef.dll`, `chrome_elf.dll`, `*.pak`,
`icudtl.dat`, `v8_context_snapshot.bin`, `locales\`, etc.). La UI va embebida dentro del `.exe`.

Para depurar con Chrome DevTools: abrir `http://127.0.0.1:9222/json/list` con la app abierta
(la UI y cada pestaña aparecen como targets CDP).

Prueba de humo automática (con la app abierta, Node 22+):

```powershell
node scripts\smoke-test.mjs
```

## Qué falta (siguientes fases)

- **Interfaz nativa en Rust** (CEF Views nativos o Win32/Direct2D) para quitar el renderer de la UI
  React (~70 MB y un proceso menos) y acercar el arranque a una app nativa.
- **Dormir pestañas de fondo** (Memory Saver propio: cerrar el browser de pestañas inactivas y
  recrearlo al activarlas) para bajar RAM con muchas pestañas.
- **Decisión de códecs/backend**: CEF con build de códecs propietarios o WebView2 en Windows;
  medir compatibilidad real (H.264/AAC) y esfuerzo.
- **Extensiones de Chrome**: sin probar; CEF tiene soporte parcial (`CefRequestContext::LoadExtension`)
  y no es el `session.loadExtension` de Electron. Sigue siendo el mayor riesgo de la migración.
- **Reutilizar la UI React completa de Jupiter**: hoy el prototipo tiene su propia UI mínima; el
  siguiente paso es montar el renderer de `mi-navegador/` con un shim que implemente `window.api`
  sobre `cefQuery` (y `onShortcut` etc.) si no se va antes a UI nativa.
- **Atajos dentro de las páginas** (Ctrl+T/W/L): hoy solo funcionan cuando el foco está en la UI;
  hace falta un `KeyboardHandler` en el cliente de pestaña.
- **Escudos**: allowlist por sitio, avisos de cookies, cosméticos/scriptlets genéricos de uBO
  (hoy solo está el script específico de YouTube), stats semanales y actualización desde la UI.
- **Actualizador / instaladores / firma**, **Mica** (Windows 11), marco sin bordes con pestañas
  integradas en la barra de título, **página de inicio/juegos**, **perfil persistente**
  (`Settings.cache_path`), **sandbox** de CEF (ahora `no_sandbox: 1` por simplicidad) y
  **accesibilidad**.
- **Comparar RAM/CPU con Jupiter Electron** en las mismas páginas (YouTube 1080p/4K) para cuantificar
  la mejora frente a Electron.

## Estructura

```
jupiter-rs/
├─ Cargo.toml
├─ resources/filters.txt   lista básica de respaldo para los escudos
├─ scripts/build.cmd       compila con MSVC + CMake + Ninja + Rust
├─ scripts/smoke-test.mjs  prueba de humo por CDP (pestañas, escudos, panel...)
├─ src/
│  ├─ main.rs              arranque: api_hash, execute_process, CefInitialize, run_message_loop
│  ├─ app.rs               CefApp, handlers de proceso, switches de rendimiento/GPU, inyección YT
│  ├─ browser.rs           init(), pestañas, navegación, callbacks de estado
│  ├─ client.rs            handlers/delegados CEF: UI, pestaña, adblock, ventana
│  ├─ router.rs            comandos cefQuery → operaciones Rust
│  ├─ shields.rs           motor adblock-rust, lista integrada, descarga/caché de listas
│  ├─ youtube.rs           script de bloqueo de anuncios de YouTube
│  ├─ state.rs             AppState, snapshot JSON, normalización de URLs
│  └─ ui_server.rs         servidor HTTP local para la UI
└─ ui/                     interfaz React + Vite (pestañas, barra, escudos)
```
