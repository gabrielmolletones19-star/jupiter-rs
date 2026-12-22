# Hito S4 — Medios/GPU en Servo 0.9.0 (primer slice real y medido)

> Fecha: 2026-12-22 (UTC) · Rama `experiments/servo-shell` (sin merge ni push)
> · Worktree `/tmp/opencode/wt-servo2` · Binario S4:
> `s2/target/release/servo-s2-shell` **163 257 648 B (155,69 MiB)**, sha256
> `4b5c26b95c51d9e38cec1a3fab4984895e8a5d655b6a91037ba4d33db2a41f63`, compilado con
> `servo = { version = "=0.9.0", features = ["media-gstreamer"] }`.
> Línea base S3 sin medios: binario copiado antes del rebuild, **162 175 584 B (154,66 MiB)**,
> sha256 `4f670602a1d663603d604672fec0b377a675ea16419a59c092c09cdb60ceca44`.
> **8 escenarios S4 + 8 de línea base**, Xvfb aislado (`:84`), **0 crashes, 0 huérfanos,
> 0 procesos marcados restantes, 16/16 salidas 0**.

**Resumen honesto:** con `media-gstreamer` **el playback local ya es real**: WebM VP9+Opus,
WebM VP8+Vorbis y MP4 H.264 Constrained Baseline+AAC reproducen de verdad en `<video>`
(`readyState=4`, `320×240`, `duration≈4,01–4,03 s`, `currentTime` avanzando, `paused=false`,
`error=null`), también iniciando con **clic real de `xdotool`** sobre el botón. El audio no
tiene salida audible en Xvfb (sin Pulse/ALSA; GStreamer cae a `fake-audio-sink` y hay un aviso
`[ALSOFT]`), pero el pipeline con pista Opus/Vorbis/AAC no da error y reproduce tanto
`muted=true` como `muted=false`. **YouTube real sigue sin reproducir**: el `<video>` nunca
recibe `src` (`readyState=0`, `networkState=0`, `error=null`, 0×0) y el player muestra
«No puedes reproducir este video en tu navegador»; en Servo 0.9.0 `MediaSource` y
`MediaCapabilities` son `undefined` y `canPlayType` devuelve `"probably"` para todo, así que
el reproductor moderno no llega a iniciar MSE. **WebGL/WebGL2/WebGPU no están disponibles en
este build** (`getContext` devuelve `null`, `navigator.gpu` es `undefined`; las features
`webgl`/`webgpu` no están en los defaults de `servo = 0.9.0` y no se activaron en S4).
`servo-media-gstreamer` 0.9.0 **elimina explícitamente los plugins `va`/`vaapi` en Linux**, y
en Xvfb se decodifica/renderiza por software (llvmpipe; CPU ~95–98 % de un núcleo durante
2 s de vídeo 320×240@15). No se asume ni se observa aceleración por hardware. DRM/Widevine
queda fuera de alcance y no se probó.

## 1. Feature, crates y build

- **Cambio mínimo de Cargo:** `s2/Cargo.toml` pasa de `servo = "=0.9.0"` a
  `servo = { version = "=0.9.0", features = ["media-gstreamer"] }` conservando los defaults
  (`aws-lc-rs`, `bundled`, `clipboard`, `default_tooling`, `js_jit`, `multiprocess`,
  `harfrust`). `s2/Cargo.lock` se actualizó (518 líneas añadidas) con **39 paquetes nuevos**:
  `gstreamer` 0.25.4 + `gstreamer-{app,audio,base,gl,gl-egl,play,sdp,video,webrtc}` y sus
  `-sys`, `glib`/`gio` 0.22.11, `servo-media-gstreamer` 0.9.0,
  `servo-media-gstreamer-render{,-unix,-android}` 0.9.0, `system-deps` 9.0.1,
  `target-lexicon`, `version-compare`, `kstring`, `pastey`, `option-operations`, `muldiv`,
  `cfg-expr`, `futures-executor`/`futures-macro`. Sin cambios en `s2/src/main.rs` ni en
  `crates/jupiter-core`.
- **Dependencias del sistema presentes:** `pkg-config --modversion gstreamer-1.0` = **1.24.2**
  con plugins base/good/bad/ugly/libav. `gst-inspect-1.0` confirma decodificadores
  `avdec_h264`, `avdec_aac`, `avdec_vp9`, `vp9dec`, `av1dec`, `vaapih264dec` (no hay
  `vaapivp9dec`/`vaapiav1dec` en este Skylake HD 520) y encoders `vp8enc`, `vp9enc`,
  `opusenc`, `vorbisenc`, `x264enc`, `openh264enc`, `avenc_aac`, `voaacenc`, `av1enc`,
  `svtav1enc`; `glsinkbin`, `playbin3`, `decodebin3`, `appsrc`, `appsink`, `autoaudiosink`
  (hijos disponibles: `pulsesink`/`alsasink`/`fakesink`; sin Pulse/ALSA cae a
  `fake-audio-sink`).
- **Build release `--locked`:** comando real (equivalente al protocolo clean-build) con
  `env -i`, `CC=clang`, `CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`,
  `PKG_CONFIG=/usr/bin/pkg-config`, `CARGO_BUILD_JOBS=2`, target existente
  `/tmp/opencode/wt-servo2/experiments/servo-shell/s2/target`, `timeout 3000`,
  `cargo build --release --locked`.
  - **Tiempo de pared:** **17:32.36** (`1052,36 s`; user 2023,88 s, sys 55,32 s, 197 % CPU).
  - **RSS máximo:** **3 893 652 kB** (~3,71 GiB).
  - **Warnings/errores:** **0 warnings, 0 errores**.
  - **Nota:** aunque el target ya existía, habilitar la feature añadió 39 crates y forzó
    recompilar el árbol Servo/WebRender/Stilo existente; por eso tardó más que un incremental
    de raíz. No fue un build limpio desde target vacío. Log completo (ignorado por git):
    `results/build-s4.log`; metadatos: [`results/build.json`](results/build.json).
  - **Tamaño:** binario **163 257 648 B / 155,69 MiB** frente a 162 175 584 B / 154,66 MiB
    de S2c: **+1 082 064 B (+1,03 MiB, +0,67 %)**. `s2/target` pasó de ~3,94 GB a
    **5 450 640 014 B / 5,08 GiB** (+1,5 GB por artefactos de GStreamer/recompilación).
  - `ldd` del binario enlaza `libgstplay-1.0`, `libgstvideo-1.0`, `libgstbase-1.0`,
    `libgstreamer-1.0`, `libgstgl-1.0`, `libgstaudio-1.0`, `libgstapp-1.0`, `libglib-2.0`,
    `libgobject-2.0`, etc. (dependencia dinámica del sistema, no estática).

## 2. Fixtures locales y método

- **Clips deterministas generados con `gst-launch-1.0`** por
  [`scripts/make_fixtures.sh`](scripts/make_fixtures.sh) (sin red; se ignoran los binarios en
  git y se regeneran con el script; hashes en [`fixtures/SHA256SUMS`](fixtures/SHA256SUMS)):
  - `vp9-opus.webm`: VP9 + Opus, 320×240@15, 4,011 s, 122 841 B.
  - `vp8-vorbis.webm`: VP8 + Vorbis, 320×240@15, 4,011 s, 148 761 B.
  - `h264-aac.mp4`: H.264 Constrained Baseline + AAC, 320×240@15, 4,032 s, 173 187 B.
- **Servidor HTTP local** [`scripts/fixture_server.py`](scripts/fixture_server.py): sirve
  páginas y clips en `127.0.0.1:0` con soporte **Range/206**; registra peticiones, rangos y
  estado. En los 5 escenarios de vídeo el clip se pidió una vez con `Range: bytes=0-` y el
  servidor respondió `206 Partial Content` (122 841/148 761/173 187 B).
- **Página** [`pages/s4-media.html`](pages/s4-media.html): `<video id="video" controls
  autoplay muted playsinline preload="auto">` (modificable por query `autoplay=0`/`muted=0`)
  + botones `Reproducir` y `Pausa` con `data-probe`, panel de estado y eventos; publica
  `S4STATE <JSON>` en `document.title` cada 400 ms y expone `window.__s4State()`.
  - Escenarios **autoplay muted**: VP9+Opus, VP8+Vorbis, H.264+AAC (comprueban inicio
    automático silenciado y avance de `currentTime`).
  - Escenarios **clic real**: `local-vp8-click` (VP8+Vorbis sin autoplay, muted) y
    `local-vp9-unmuted` (VP9+Opus sin autoplay, `muted=false`), con `xdotool` real sobre
    las coordenadas `data-probe` del botón (obtenidas del snapshot F9).
- **Aislamiento:** Xvfb propio en `:84` (1280×800×24, GLX/llvmpipe, `-nolisten tcp`),
  `HOME`/`XDG_*` temporales bajo `/tmp/opencode/s4-home/<escenario>-*`, marcador
  **`JUPITER_S4_TEST=1`** en todos los procesos propios. No se tocó `DISPLAY=:0.0` ni
  procesos/ventanas ajenas. Cierre con `Ctrl+Q` real y limpieza solo de grupos propios o
  procesos con marcador `/proc/<pid>/environ`; `_summary.json` deja
  `cleanup: {"xvfb_stopped": true, "killed_leftovers": [], "remaining_servo_marked": []}`.
- **Medición:** `s2/scripts/measure.py --pid <pid> --interval {2,3}s` (PSS/RSS/privada/CPU/
  hilos/procesos) durante la reproducción local y tras la carga/click de YouTube.
- **Sonda:** `--post-load-js` en el primer `Complete` + F9 (`snapshot`) repetido para leer
  estado/coordenadas; consola (`S2_CONSOLE`), errores/panics/crashes, bloqueos de Escudos y
  capturas con PIL `ImageGrab` del Xvfb aislado.

## 3. Resultados de playback local real

Todos los escenarios nuevos terminan con **`readyState=4`**, `networkState=1`,
`error=null`, `videoWidth=320`, `videoHeight=240`, `paused=false`, `playErrors=[]` y todos
los checks del runner en `true` (9/9 en autoplay; 11/11 en clic). `getVideoPlaybackQuality`
no está expuesto (`quality: null`).

| Escenario | Códec / contenedor | Modo | `readyState` | `videoWidth×Height` | `duration` (s) | `currentTime` (s) observado | Botón/clic real | Checks | PSS / privada / hilos / CPU 2 s |
|---|---|---|---:|---|---:|---|---|---|---|
| `local-vp9-opus` | WebM VP9+Opus | `autoplay muted` | 4 | 320×240 | 4,017 | 0 → 1,003 → 3,509 | no aplica (autoplay) | 9/9 OK | 276,04 MiB / 259,37 MiB / 63 / **98,44 %** |
| `local-vp8-vorbis` | WebM VP8+Vorbis | `autoplay muted` | 4 | 320×240 | 4,011 | 0 → 1,003 → 3,507 | no aplica (autoplay) | 9/9 OK | 273,92 MiB / 257,22 MiB / 65 / **97,21 %** |
| `local-h264-aac` | MP4 H.264 Constrained Baseline+AAC | `autoplay muted` | 4 | 320×240 | 4,032 | 0,502 → 1,002 → 3,507 | no aplica (autoplay) | 9/9 OK | 308,73 MiB / 290,12 MiB / 66 / **96,81 %** |
| `local-vp8-click` | WebM VP8+Vorbis | sin autoplay, muted | 4 | 320×240 | 4,011 | 0 (pausado) → 0,502 tras clic → 3,008 | **sí** (`click_ok=true`, `clicks=1`, `playResolved=1`) | 11/11 OK | 272,98 MiB / 256,30 MiB / 65 / **95,25 %** |
| `local-vp9-unmuted` | WebM VP9+Opus | sin autoplay, `muted=false` | 4 | 320×240 | 4,017 | 0 (pausado) → 0,503 tras clic → 3,008 | **sí** (`click_ok=true`, `clicks=1`, `playResolved=1`) | 11/11 OK | 273,23 MiB / 256,56 MiB / 63 / **95,19 %** |

- **Evidencia de reproducción real:** en la secuencia de eventos aparecen
  `durationchange` → `loadedmetadata` → `loadeddata` → `canplay` → `canplaythrough` →
  `play` → `playing`; `currentTime` avanza ~1 s por segundo real; las capturas muestran las
  barras SMPTE reales del `videotestsrc` (no un frame negro): `screenshots/local-vp9-opus.png`,
  `local-vp8-vorbis.png`, `local-h264-aac.png`, `local-vp8-click-before.png`,
  `local-vp8-click-after-click.png`, `local-vp9-unmuted-after-click.png`. Antes del clic en
  `local-vp8-click` la captura muestra el póster/frame inicial y controles
  «00:00 / Infinity:NaN:NaN» (los controles nativos no refrescan bien la duración inicial);
  tras el clic muestran «00:03 / 00:04» reproduciendo. El estado JS sí tenía
  `duration=4,011` y `readyState=4` antes del clic.
- **Línea base sin medios (mismo runner, binario S3):** los 5 escenarios locales quedan en
  `readyState=0`, `networkState=1`, `duration=null`, `videoWidth/Height=0`, `currentTime=0`,
  `paused=false` (el `play()` queda pendiente), sin avance y sin `src` decodificado; checks de
  reproducción en `false` (solo `click_ok`/`no_media_error` positivos). PSS 250,72–253,50 MiB,
  47 hilos, CPU 6,9–7,4 % (sin decode), `muted=false` no cambia el resultado. Esto confirma
  que el salto cualitativo es la feature `media-gstreamer`, no el fixture.
- **Audio en Xvfb:** no hay PulseAudio/ALSA/PipeWire. El shell emite en cada escenario
  `[ALSOFT] (EE) Failed to connect PipeWire event context (errno: 112)` y, al cerrar,
  `GStreamer-CRITICAL **: gst_bus_set_flushing: assertion 'GST_IS_BUS (bus)' failed`
  (no fatal: salida 0, 0 crashes, 0 huérfanos). Con `gst-launch-1.0 playbin ...` el error
  literal del sink es `WARNING: from element /GstAutoAudioSink:audiosink: Failed to connect:
  Connection refused` (`gst_pulseringbuffer_open_device (): /GstPulseSink:audiosink-actual-sink-pulse`)
  y el pipeline termina igualmente con `fake-audio-sink`; probar
  `GST_AUDIO_SINK=fakesink` **no** evita el intento de Pulse (se verificó que
  `autoaudiosink` no lee esa variable en esta versión). En el shell, `muted=true` y
  `muted=false` reproducen sin `playErrors`; **no hay salida audible real verificable en
  Xvfb**, solo el camino de decodificación/fallback. En escritorio hará falta un sink real
  (Pulse/PipeWire/ALSA).
- **Observación exploratoria (no es check final):** durante pruebas previas, invocar
  `v.play()` sobre un vídeo ya en reproducción (y/o asignar `v.currentTime=0` estando
  reproduciendo) dejó `currentTime` congelado en el último valor con `paused=false` y
  `readyState=4` tras emitir `seeking`/`seeked`; no se investigó si es limitación de
  `servo-media-gstreamer`/seek. El clic real desde pausa sí arranca y avanza normalmente.

## 4. YouTube real (Big Buck Bunny, `watch?v=YE7VzlLtp-4`)

- **Carga:** `HeadParsed` → `Complete` en **5,445 s** (línea base S3: 8,327 s; variación de
  red/tiempo, no se repitió). Título de página correcto en el player, 0 crashes.
- **Estado exacto del `<video>`** (sonda al `Complete`, tras esperar 5 s, tras **dos clics
  reales** en `(344, 248)` —centro de `playerRect`/vídeo— y al final; todos idénticos):
  - `readyState=0`, `networkState=0`, `error=null` (sin `errorMessage`),
    `srcAttr=""`, `currentSrc=""`, `paused=true`, `ended=false`, `muted=false`,
    `autoplay=false`, `controls=false`, `currentTime=0`, `duration=null`,
    `videoWidth=0`, `videoHeight=0`, `buffered=[]`, `seeking=false`, `videoCount=1`.
  - Texto visible literal del reproductor (y `bodyText` de la sonda):
    **«VE Omitir navegación Acceder No puedes reproducir este video en tu navegador.
    Más información 0:00 / 9:57»**. Captura: `screenshots/youtube.png` (y
    `youtube-before-click.png`); mismo estado visual que la línea base.
- **Consola y Escudos:** 18 mensajes (`5 Log`, `1 Info`, `11 Error`); los 11 errores son la
  misma línea de `ytmainappweb.base_module_set`:
  `Error at https://www.youtube.com/s/_/ytmainappweb/_/js/k=ytmainappweb.base_module_set.en_US.MvPHkR1xCvA.2021.O/.../m=late,app:2427:116 ki`
  (el mensaje llega truncado por el motor/player; no contiene el texto de excepción).
  5 peticiones bloqueadas por Escudos: `static.doubleclick.net/instream/ad_status.js`,
  `googleads.g.doubleclick.net/pagead/id` ×2 y `google.co.ve|google.com/pagead/lvz`.
  Logs de GStreamer: `[ALSOFT] ... PipeWire ... errno: 112` y 4× `gst_bus_set_flushing`
  no fatal al cerrar. Captura y consola completas en `results/youtube.json` y
  `results/youtube.log`.
- **Causa observada (sin inventar reproducción):** el `<video>` nunca recibe `src` ni se
  intenta decodificar (`readyState=0`, sin error de códec). La sonda de APIs en `s4-gpu.html`
  (misma build) muestra `typeof MediaSource === "undefined"`,
  `typeof ManagedMediaSource === "undefined"`, `typeof navigator.mediaCapabilities === "undefined"`,
  y `canPlayType` devuelve `"probably"` para VP9/Opus, VP8/Vorbis, H.264+AAC (Base/High) y
  AV1+AAC. Es decir: los códecs locales sí están (probados en §3), pero **falta MSE
  (`MediaSource`) y el player de YouTube no elige un fallback progresivo**; muestra su
  mensaje de navegador no compatible. No hubo evidencia de DRM/Widevine ni de fallo de red;
  no se probó un embed/fallback alternativo.
- **Recursos:** carga (ventana 3 s) **614,30 MiB PSS / 595,51 MiB privada / 78 hilos**,
  CPU 18,54 % (3,021 s); tras intentos de clic **620,75 MiB PSS / 601,96 MiB privada /
  76 hilos**, CPU 1,65 % (3,021 s; **no se midieron 10 s de reproducción porque no arrancó**).
  Línea base S3: 570,16 MiB PSS / 53 hilos / 21,43 % (carga) y 576,18 MiB PSS / 52 hilos /
  1,98 % (tras clic). El nuevo backend añade ~38–45 MiB PSS y ~23–25 hilos en esa página.

## 5. WebGL / WebGPU / GPU y aceleración

Escenario `gpu` (`pages/s4-gpu.html`, Xvfb/llvmpipe, ventana 1024×768):

```json
{
  "webglContextType": null,
  "webgl2ContextType": null,
  "webgl": {"available": false},
  "webgl2": {"available": false},
  "webgpu": {"canvasContext": null, "navigatorGpuType": "undefined",
             "available": false, "adapter": null, "error": null},
  "mediaApi": {
    "MediaSourceType": "undefined",
    "ManagedMediaSourceType": "undefined",
    "mediaCapabilitiesType": "undefined",
    "canPlayType": {
      "webm_vp9_opus": "probably", "webm_vp8_vorbis": "probably",
      "mp4_avc1_base_aac": "probably", "mp4_avc1_high_aac": "probably",
      "mp4_av1_aac": "probably"
    }
  }
}
```

- `canvas.getContext("webgl")` y `getContext("webgl2")` devuelven `null`;
  `canvas.getContext("webgpu")` devuelve `null`; `navigator.gpu` es `undefined`;
  `navigator.mediaCapabilities` es `undefined`; `MediaSource` es `undefined`.
- **Motivo:** este build usa `servo = "=0.9.0"` con sus **features por defecto**, que no
  incluyen `webgl` ni `webgpu` (existen en `servo` 0.9.0 como features separadas
  `webgl`/`webgpu`/`default_web_features`, pero S4 solo añadió `media-gstreamer` como pedía
  el alcance). Aunque se activaran, Xvfb usa **llvmpipe** (software) y no hay GPU real
  expuesta; no se asume aceleración. Captura: `screenshots/gpu.png`.
- **GStreamer HW/VA-API:** aunque el sistema tiene plugins VA-API (`vaapih264dec`; no
  `vaapivp9dec`/`vaapiav1dec` en Skylake HD 520), el código de
  `servo-media-gstreamer` 0.9.0 (`lib.rs`, `init_with_plugins`) en Linux hace
  `registry.find_plugin("va")`/`"vaapi"` y **`registry.remove_plugin(...)`** para ambos;
  Servo 0.9.0 no expone VA-API por esta vía. El render de vídeo usa `glsinkbin`/`appsink`
  contra el contexto GL de Servo (en Xvfb llvmpipe). El CPU de ~95–98 % de un núcleo durante
  los 2 s de reproducción es coherente con decodificación/render por software; **no se midió
  GPU/VA-API real ni 1080p**.

## 6. Recursos medidos: antes (S3 sin media) vs después (S4 con media)

Mismo script/runner, Xvfb aislado, una pasada por escenario, `measure.py` con ventana de
2 s (vídeo local) o 3 s (control/GPU/YouTube; en YouTube la ventana de 3 s es tras el intento,
no hay 10 s de reproducción). Valores en MiB; CPU = % de 1 núcleo.

| Escenario | Binario | Procs / hilos | PSS | RSS | Privada | CPU | `Complete` | Ventana lista |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `jupiter-control` | S3 (sin media) | 1 / 47 | 253,75 | 284,89 | 233,14 | 0,00 % | 0,358 s | 0,220 s |
| `jupiter-control` | **S4 (media)** | 1 / **48** | **258,42** | 288,02 | 241,99 | 5,30 %* | 0,237 s | 0,141 s |
| `gpu` | S3 | 1 / 47 | 210,36 | 239,07 | 190,04 | 4,30 % | 0,288 s | 0,155 s |
| `gpu` | **S4** | 1 / **48** | **215,44** | 242,59 | 199,33 | 3,32 % | 0,931 s† | 0,124 s |
| `local-vp9-opus` | S3 | 1 / 47 | 253,14 | 282,02 | 232,77 | 7,41 % | 0,267 s | 0,153 s |
| `local-vp9-opus` | **S4** | 1 / **63** | **276,04** | 304,99 | 259,37 | **98,44 %** | 2,830 s | 0,129 s |
| `local-vp8-vorbis` | S3 | 1 / 47 | 252,58 | 281,51 | 232,18 | 6,90 % | 0,281 s | 0,161 s |
| `local-vp8-vorbis` | **S4** | 1 / **65** | **273,92** | 302,89 | 257,22 | **97,21 %** | 2,856 s | 0,125 s |
| `local-h264-aac` | S3 | 1 / 47 | 250,72 | 279,77 | 230,30 | 6,92 % | 0,293 s | 0,169 s |
| `local-h264-aac` | **S4** | 1 / **66** | **308,73** | 341,71 | 290,12 | **96,81 %** | 2,832 s | 0,129 s |
| `local-vp8-click` | S3 | 1 / 47 | 252,90 | 281,89 | 232,50 | 6,91 % | 0,251 s | 0,143 s |
| `local-vp8-click` | **S4** | 1 / **65** | **272,98** | 301,91 | 256,30 | **95,25 %** | 2,809 s | 0,129 s |
| `local-vp9-unmuted` | S3 | 1 / 48 | 253,50 | 282,48 | 233,11 | 6,92 % | 0,254 s | 0,142 s |
| `local-vp9-unmuted` | **S4** | 1 / **63** | **273,23** | 302,12 | 256,56 | **95,19 %** | 2,795 s | 0,129 s |
| `youtube` (carga, 3 s) | S3 | 1 / 53 | 570,16 | 600,05 | 549,36 | 21,43 % | 8,327 s | 0,118 s |
| `youtube` (carga, 3 s) | **S4** | 1 / **78** | **614,30** | 647,72 | 595,51 | 18,54 % | 5,445 s | 0,123 s |
| `youtube` (tras clic, 3 s) | S3 | 1 / 52 | 576,18 | 606,08 | 555,39 | 1,98 % | — | — |
| `youtube` (tras clic, 3 s) | **S4** | 1 / **76** | **620,75** | 654,17 | 601,96 | 1,65 % | — | — |

\* CPU de ventana corta con timers/animaciones/Xvfb; ruido alto (la misma página en S3 midió
0–78 % en corridas distintas). † `gpu` S4 crea un `<video>` para `canPlayType`, lo que
inicializa el subsistema de medios; en la corrida sin ese elemento la carga fue ~0,2 s. La
tendencia robusta: el backend de medios añade **~+4,7 MiB PSS / +1 hilo en reposo**
(`jupiter-control`), y **~+19–22 MiB PSS / +16–19 hilos** para VP8/VP9 y **~+58 MiB** para
H.264+AAC al reproducir 320×240@15 en llvmpipe; la carga de una página con medios pasó de
~0,26 s a ~2,8 s (incluye inicialización/escaneo de GStreamer y precarga; en pasadas
exploratorias el `Complete` varió 0,95–3,10 s). `window_ready` no empeoró (~0,13 s vs
0,14–0,17 s). **Tamaño de build:** +1,03 MiB de binario; +1,5 GB de `target/`.

### Regresión funcional S2b/S2c

Con el binario S4 se ejecutaron los smokes existentes en Xvfb aislado con sus marcadores y
out-dirs temporales: `smoke_s2b.py` **s2b 47/47** y **s2b-mp 47/47** OK; `smoke_s2c.py`
**s2c-mp 22/22**, **shields 21/21**, **shields-mp 21/21**, **palette 8/8** OK y **s2c
mono 22/22** en reintento (la primera pasada dio 21/22 por un check transitorio «3 pestañas
despiertas al inicio»; el binario S3 también dio 22/22 y el S4 reintentado 22/22). Todas las
salidas 0 y 0 huérfanos/crashes. `smoke.py` de S2a está desactualizado respecto al título
de S2b (`"Nueva pestaña — Jupiter"`): falla exactamente igual con el binario S3 viejo, no es
una regresión de S4. No se modificó `s2/src/main.rs` ni S3.

## 7. Hallazgos API de medios, bloqueos y qué falta

- **Lo que ya funciona en Servo 0.9.0 + `media-gstreamer`:** `<video>` con WebM
  VP9+Opus, WebM VP8+Vorbis y MP4 H.264 Constrained Baseline+AAC; `readyState` 0→4,
  `loadedmetadata`/`loadeddata`/`canplay`/`canplaythrough`/`playing`, `duration`,
  `videoWidth/Height`, `currentTime` avanzando, `play()` desde pausa con gesto real, `muted`
  y `autoplay muted`, Range HTTP 206, `error` nulo, `playErrors=[]`, captura visual de frames
  reales. `servo` 0.9.0 `canPlayType` responde `"probably"` a todos los códecs probados
  (incluso AV1) sin distinguir disponibilidad real; `getVideoPlaybackQuality` no está
  disponible (`null`).
- **Bloqueo principal de YouTube:** falta `MediaSource` (MSE) y `MediaCapabilities`;
  el player moderno no asigna `src` y muestra su mensaje de incompatibilidad. Los códecs del
  sistema sí están y el playback local los usa. También siguen ausentes las APIs de S3
  (`IntersectionObserver`, `indexedDB`, `ResizeObserver`,
  `PerformanceNavigationTiming.fetchStart`). DRM/Widevine no está soportado ni probado.
- **GPU/WebGL/WebGPU:** no disponibles en este build (features `webgl`/`webgpu` no activadas
  en los defaults de Servo 0.9.0; no se añadieron para no salir del alcance S4 de
  `media-gstreamer`). Además Xvfb/llvmpipe es software; no hay VA-API: `servo-media-gstreamer`
  0.9.0 elimina los plugins `va`/`vaapi` en Linux. Para evaluar WebGL/WebGPU habría que
  compilar con esas features y, para aceleración real, disponer de display/GPU fuera de Xvfb
  y revisar el bloqueo de VA-API.
- **Audio:** en Xvfb no hay dispositivo; el pipeline cae a `fake-audio-sink` con el aviso
  `[ALSOFT] Failed to connect PipeWire event context (errno: 112)`; `GST_AUDIO_SINK=fakesink`
  no evita el intento de Pulse porque `autoaudiosink` no lo consulta. `muted=false` reproduce
  vídeo sin error en el shell, pero no se verificó audio audible; hace falta probar en
  escritorio con Pulse/PipeWire/ALSA real. Al cerrar aparece
  `GStreamer-CRITICAL ... gst_bus_set_flushing ...` (no fatal).
- **Otras limitaciones:** clips 320×240@15fps, no 1080p; no se midió rendimiento 1080p/AV1
  ni CPU con GPU real; `--post-load-js` solo se evalúa una vez; una pasada por escenario;
  el `Complete` de medios varió 0,95–3,10 s entre pasadas; el binario base para el antes/
  después se copió antes del rebuild (no está versionado); DRM/Windows/Media Foundation
  fuera de alcance.

## 8. Conclusión S4 y promoción

- **S4 (primer slice real y medido): logrado con salvedades.** La feature
  `media-gstreamer` compila `--locked` sin warnings y convierte un `<video>` local en
  reproducción real verificada en 3 contenedores/códecs, con clic real y métricas. Coste:
  +1,03 MiB de binario, ~+4,7 MiB PSS en reposo, ~+19–58 MiB PSS y ~95–98 % de un núcleo al
  reproducir 320×240@15 en Xvfb/llvmpipe, y ~+2,5 s en el `Complete` de la página de medios.
- **No promocionar el shell a `master` como sustituto de CEF:** YouTube 1080p real sigue
  bloqueado por MSE/API del motor (no por códecs, que ya funcionan localmente); WebGL/WebGPU
  no están habilitados; VA-API está desactivado explícitamente en `servo-media-gstreamer`
  0.9.0; audio audible sin verificar; DRM/Widevine fuera de alcance. S4 queda como
  experimento reproducible y base para el siguiente salto.
- **Siguiente trabajo recomendado:** (1) habilitar y probar `webgl`/`webgpu` en una build
  experimental (con llvmpipe y con display real); (2) abordar `MediaSource`/MSE (upstream o
  parche local) para YouTube y probar 1080p/AV1; (3) audio real en escritorio y decisión
  sobre el bloqueo VA-API de Servo 0.9.0; (4) S2d de shell (chrome persistente, popups,
  animación/`EngineBackend`, descargas nativas sin API). No se tocó `src/` de Jupiter ni
  docs fuera de esta rama.

## 9. Reproducción

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
cd /tmp/opencode/wt-servo2/experiments/servo-shell

# 1) Fixtures deterministas (clips ignorados por git; hashes en fixtures/SHA256SUMS)
bash s4/scripts/make_fixtures.sh

# 2) Smoke S4 completo en Xvfb aislado (:84, JUPITER_S4_TEST=1, /tmp/opencode/s4-home)
python3 s4/scripts/run_s4.py --list
python3 s4/scripts/run_s4.py

# 3) Línea base S3 sin medios (mismo runner; requiere el binario S3 sin media)
#    El binario base usado se copió antes del rebuild; si no se tiene:
#    compilar el commit 7f4e9a9 o pasar --bin <ruta-al-servo-s2-shell-sin-media>
python3 s4/scripts/run_s4.py --bin /tmp/opencode/servo-s2-shell-s3-bin \
  --prefix baseline- --summary-file _summary_baseline.json

# 4) Un escenario suelto
python3 s4/scripts/run_s4.py --only local-vp9-opus,youtube
```

- **Scripts:** `s4/scripts/run_s4.py` (orquestador, sondas, clics `xdotool`, capturas,
  métricas, limpieza), `fixture_server.py` (HTTP con Range), `make_fixtures.sh` (GStreamer);
  páginas: `s4/pages/s4-media.html`, `s4/pages/s4-gpu.html`.
- **Resultados:** `s4/results/*.json` (8 S4 + 8 baseline + `_summary.json`,
  `_summary_baseline.json`, `build.json`), logs `*.log` ignorados por git; capturas en
  `s4/screenshots/*.png` (28 PNG, ~1,7 MiB). Clips en `s4/fixtures/*.{webm,mp4}` ignorados;
  `s4/fixtures/SHA256SUMS` versionado.
