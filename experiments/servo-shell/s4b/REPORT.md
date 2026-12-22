# Hito S4b + S2d (primer slice) — WebGL/WebGPU reales, MSE/YouTube, audio aislado e historial propio

> Fecha: 2026-12-22 (UTC) · Rama `experiments/servo-shell` (sin merge ni push)
> · Worktree `/tmp/opencode/wt-servo2` · Binario S4b:
> `s2/target/release/servo-s2-shell` **182 764 088 B (174,30 MiB)**, sha256
> `f2fd3bc3ed386705a4954d4c5cef6da225424ef2e825baabe41506f328b74dd2`,
> compilado con `servo = { version = "=0.9.0", features = ["media-gstreamer", "webgl", "webgpu"] }`
> y `dom_webgl2_enabled`/`dom_webgpu_enabled` activados en `Preferences`.
> Línea base S4a (mismo runner): binario copiado antes del rebuild
> `/tmp/opencode/servo-s2-shell-s4a-bin`, **163 257 648 B (155,69 MiB)**, sha256
> `4b5c26b95c51d9e38cec1a3fab4984895e8a5d655b6a91037ba4d33db2a41f63`.
> **9 escenarios S4b + 6 de línea base S4a**, Xvfb aislado (`:83`), **0 crashes,
> 0 huérfanos, 0 procesos marcados restantes**.

**Resumen honesto:** se activaron `webgl` y `webgpu`: **WebGL 1 y WebGL 2 funcionan de
verdad** en Xvfb/llvmpipe (`getContext` real, renderer `Mozilla/Servo` /
`UNMASKED_RENDERER_WEBGL=Mesa llvmpipe (LLVM 20.1.2, 256 bits)`, clear + triángulo
`drawArrays` + `readPixels`: centro `[255,0,0,255]`, esquina `[26,128,230,255]`,
`glGetError=0`) y **WebGPU también responde** (`navigator.gpu` objeto,
`canvas.getContext('webgpu')` real, `requestAdapter()` devuelve adaptador
`Intel(R) HD Graphics 520 (SKL GT2)`, `requestDevice()` OK). **MSE sigue sin existir en
Servo 0.9.0**: no hay interfaz `MediaSource`, `ManagedMediaSource` ni
`MediaCapabilities` en el código/WebIDL del motor (solo un `/*or MediaSource */`
comentado y un TODO), sin feature ni pref que lo active; YouTube (`watch?v=YE7VzlLtp-4`)
sigue sin recibir `src` y muestra «No puedes reproducir este video en tu navegador»
(`readyState=0`, `currentTime=0`, `error=null`, `play()` queda pendiente), mientras que un
**H.264 progresivo remoto** (MDN `flower.mp4`, 960×540, 5,055 s) sí reproduce real con
GStreamer (`readyState=4`, `currentTime` avanzando), delimitando que el fallo de YouTube es
MSE/API y no de códecs/red. **Audio:** se montó una pila **aislada** (dbus-daemon +
PipeWire + pipewire-pulse + WirePlumber en `XDG_RUNTIME_DIR` temporal, sink nulo
`s4b-null-sink`, sin tocar el audio del escritorio) y el shell unmuted con clic real envía
un `sink-input` activo (`Pausado: no`, volumen 100 %, `Destino: 16 = s4b-null-sink` con
estado `RUNNING`, `application.name=servo-s2-shell`, `media.name=Audio`); no se verificó
sonido audible en altavoces. **S2d:** se añadió una pila de historial propia por pestaña
(`Vec<String>` + índice) con `WebView::load(url)` para atrás/adelante; 14/14 checks y 2/2
de redirección: A→B→C, atrás/adelante, dormir/despertar con `--sleep-after-secs 2`
(`history_restore=own_stack`), `--restore-session` con sidecar `session-history.txt` y
redirección 302 sin duplicar. **Coste:** +18,60 MiB de binario (+11,95 %), ~25:16 de build
(24:59,84 de dependencias + 16,16 s de raíz tras corregir un error propio), 0 warnings;
en reposo `jupiter://newtab` +18,13 MiB PSS / +1 hilo; la página `gpu` +61,01 MiB PSS /
+5 hilos; YouTube +47–58 MiB PSS / +4 hilos; `target/` 6,93 GiB (+1,85 GiB). Regresión
S2b 47/47, S2c-mp 22/22, shields 21/21, palette 8/8 y S2c mono 22/22 en tercer intento
(transitorio pre-existente «3 pestañas despiertas al inicio»).

## 1. Features, crates y build

- **Cambio de Cargo:** `s2/Cargo.toml`:
  `servo = { version = "=0.9.0", features = ["media-gstreamer", "webgl", "webgpu"] }`
  (se conservan los defaults `aws-lc-rs`, `bundled`, `clipboard`, `default_tooling`,
  `js_jit`, `multiprocess`, `harfrust`). `s2/Cargo.lock` pasa de 879 a 911 bloques
  `[[package]]` (**+32**, **31 nombres únicos nuevos**): `servo-webgl` 0.9.0,
  `servo-webgpu` 0.9.0, `servo-webgpu-traits` 0.9.0, `servo-script-webgpu` 0.9.0,
  `mozangle` 0.7.1, `wgpu-core{,-deps-apple,-deps-emscripten,-deps-windows-linux-android}`
  30.0.2, `wgpu-hal` 30.0.2, `wgpu-types` 30.0.2, `wgpu-naga-bridge` 30.0.2, `naga` 30.0.2,
  `naga-types` 30.0.2, `ash` 0.38.0+1.3.281, `spirv` 0.4.0+sdk-1.4.341.0,
  `gpu-allocator` 0.28.0, `khronos-egl` 6.0.0, `glutin_wgl_sys` 0.6.1, `range-alloc`,
  `raw-window-metal`, `ordered-float`, `codespan-reporting`, `document-features`, `litrs`,
  `macro_rules_attribute{,-proc_macro}`, `presser`, `unicode-width`, `bit-set`,
  `bit-vec`. Sin paquetes eliminados.
- **Prefs en `s2/src/main.rs`:** `preferences.dom_webgl2_enabled = true;` y
  `preferences.dom_webgpu_enabled = true;` (ambas `false` por defecto en
  `servo-config-0.9.0/prefs.rs`; WebGL1 depende solo de la feature `webgl`).
- **Build release `--locked`:** mismo protocolo que S4 (`build.sh` con `env -i`,
  `CC=clang`, `CXX=clang++`, `LIBCLANG_PATH=/usr/lib/llvm-18/lib`,
  `PKG_CONFIG=/usr/bin/pkg-config`, `CARGO_BUILD_JOBS=2`, target existente
  `s2/target`, `timeout 4200`).
  - **Primera pasada (dependencias + raíz):** `24:59.84` pared (`1499,84 s`; user
    2843,80 s, sys 88,42 s, 195 % CPU), RSS máximo **4 367 876 kB (4 265,5 MiB)**;
    compiló `mozangle` (ANGLE C++ con `clang++`), `servo-webgl`, `servo-webgpu`,
    `wgpu-*`, `servo-script` y `servo` con **0 warnings**, y falló solo al compilar la
    raíz `servo-s2-shell` por un error de tipos propio en `wake_tab`
    (`Option<(Vec<String>,usize)>` vs `Option<(Vec<Url>,usize)>`, `E0308`), corregido sin
    tocar dependencias.
  - **Recompilación incremental de la raíz:** `0:16.16` pared (user 22,00 s, sys 1,94 s,
    148 % CPU), RSS máximo **1 172 328 kB (1 144,9 MiB)**, **0 warnings / 0 errores**,
    salida 0. **Total pared ~25:16,00** (25:16,00 reales; log de la primera pasada en
    `results/build-s4b.log`, metadatos en [`results/build.json`](results/build.json)).
  - **Tamaño:** binario **182 764 088 B / 174,30 MiB** frente a S4a 163 257 648 B /
    155,69 MiB: **+19 506 440 B (+18,60 MiB, +11,95 %)**. `s2/target` pasa de
    5 450 640 014 B (5,08 GiB) a **7 438 722 755 B (6,93 GiB)** (+1,85 GiB, +36,47 %).
  - `ldd` mantiene las bibliotecas GStreamer y añade enlace directo a `libGL.so.1`,
    `libEGL.so.1`, `libGLX.so.0` (ya presentes en el sistema); `libvulkan` no figura en
    `ldd` (wgpu/ash la carga dinámicamente). `mozangle` se enlaza estáticamente (traductor
    ANGLE usado por `servo-script` para validar shaders WebGL).

## 2. WebGL / WebGL2 / WebGPU reales

Escenario `gpu` (`s4b/pages/s4b-gpu.html`, Xvfb `:83`, `LIBGL_ALWAYS_SOFTWARE=1`,
ventana 1024×768, `--post-load-js` + F9 + captura). Resultado literal en
[`results/gpu.json`](results/gpu.json):

- **WebGL 1:** `getContext('webgl', {preserveDrawingBuffer:true})` → contexto real;
  `webglContextType="webgl"`, `VENDOR="Mozilla/Servo"`, `RENDERER="Mozilla/Servo"`,
  `VERSION="WebGL 1.0"`, `SHADING_LANGUAGE_VERSION="WebGL GLSL ES 1.0"`,
  `MAX_TEXTURE_SIZE=16384`, 16 extensiones; `WEBGL_debug_renderer_info`:
  `UNMASKED_VENDOR_WEBGL="Mesa"`, **`UNMASKED_RENDERER_WEBGL="llvmpipe (LLVM 20.1.2, 256 bits)"`**.
  - `clearColor(0.1,0.5,0.9,1)` + `clear` + `readPixels(2,2)` →
    **`clearPixel=[26,128,230,255]`** (`#1a80e6`).
  - Triángulo real con shaders GLSL ES 1.00, VBO y `drawArrays(TRIANGLES,0,3)`:
    `draw.ok=true`, `errors=[]`, `glError=0`, **`centerPixel=[255,0,0,255]`**,
    **`cornerPixel=[26,128,230,255]`**, `triangleDrawn=true`.
- **WebGL 2:** `getContext('webgl2', ...)` → contexto real; `version="WebGL 2.0"`,
  GLSL ES 3.00, 4 extensiones, mismo `unmaskedRenderer` llvmpipe; clear
  `[26,128,230,255]`, triángulo GLSL ES 3.00 (`#version 300 es`) OK:
  centro `[255,0,0,255]`, esquina `[26,128,230,255]`, `glError=0`.
- **WebGPU:** `typeof navigator.gpu === "object"`, `canvas.getContext('webgpu')` devuelve
  contexto (`canvasContext="webgpu"`), `navigator.gpu.requestAdapter()` resuelve un
  adaptador real (`available=true`, `adapter.info`: `vendor="32902"`,
  `device="6422"`, `description="Intel(R) HD Graphics 520 (SKL GT2)"`), y
  `adapter.requestDevice()` resuelve `{ok:true}` (`webgpuAsyncDone=true`, `error=null`).
  Solo se probó **creación de contexto/adaptador/dispositivo** (sin benchmark de dibujo
  WebGPU ni 1080p); el adaptador reportado por wgpu es la GPU Intel vía Vulkan, no
  llvmpipe (el render GLX/WebGL sí es llvmpipe).
- **Línea base S4a (mismo runner/página):** `webglContextType=null`,
  `webgl2ContextType=null`, `webgpu={canvasContext:null, navigatorGpuType:"undefined",
  available:false}`, checks WebGL/WebGPU en `false` (13/13 checks fallidos en `gpu`
  baseline), confirmando que el salto viene de las features/prefs.
- **Captura:** `screenshots/gpu.png` (51 964 B, 1024×768); contiene los canvas
  renderizados (muestreo PIL: ~3 040 píxeles rojos y ~6 650 azules en la zona superior,
  p. ej. píxel `(96,68)=(255,0,0)`).
- **Observación:** en `jupiter://newtab` el probe de control ve `navigator.gpu` como
  `"undefined"` (mientras `webgl=true`), pero en `http://127.0.0.1:<puerto>/gpu` es
  `"object"`; probablemente por contexto seguro/esquema propio no registrado como
  trustworthy. No se investigó más; WebGL sí funciona en `jupiter://newtab`.

## 3. MSE / YouTube: investigación en Servo 0.9.0 y resultado real

- **Investigación de código (crates del registro usados por el build):**
  - `servo-script-bindings-0.9.0/webidls/HTMLMediaElement.webidl:8`:
    `typedef (MediaStream /*or MediaSource */ or Blob) MediaProvider;` — `MediaSource`
    está **comentado**.
  - `grep -rniE 'media.?source|managedmedia|media.?capabilit'` en `servo-0.9.0`,
    `servo-script-0.9.0`, `servo-script-bindings-0.9.0`, `servo-config-0.9.0`,
    `servo-embedder-traits-0.9.0`: no existe la interfaz `MediaSource`, ni
    `ManagedMediaSource`, ni `navigator.mediaCapabilities`; solo aparecen
    `queue_dedicated_media_source_failure_steps` (excepción
    `"Media source is not supported"`), el comentario TODO en
    `dom/html/embedded_content/htmlmediaelement.rs:1869` («TODO Step 7.3. If the media
    element's assigned media provider object is a MediaSource...») y
    `HTMLMediaElement.webidl`.
  - `Navigator.webidl` no declara `mediaCapabilities`; `servo-config-0.9.0/prefs.rs` no
    tiene pref de MSE/MediaCapabilities. **No hay feature de Cargo, pref ni flag que
    active MSE en Servo 0.9.0**; no se puede habilitar desde el embedder sin implementar
    o parchear el motor.
- **YouTube real (`https://www.youtube.com/watch?v=YE7VzlLtp-4`):**
  - Carga `Complete` en **5,252 s** (línea base S4a: 5,248 s), título
    `Big Buck Bunny - YouTube`, 0 crashes.
  - `final_state` literal: `MediaSource`, `ManagedMediaSource` y
    `navigator.mediaCapabilities` → `"undefined"`; `canPlayType` → `"probably"` para
    VP9/VP8/H.264/AV1+AAC; `<video>` único: `readyState=0`, `networkState=0`,
    `error=null`, `srcAttr=""`, `currentSrc=""`, `paused=false` (tras `play()`),
    `currentTime=0`, `duration=null`, `videoWidth/Height=0`, `buffered=[]`; texto visible
    literal **«VE Omitir navegación Acceder No puedes reproducir este video en tu navegador.
    Más información 0:00 / 9:57»**; captura `screenshots/youtube.png` (29 642 B).
  - **Clics reales y `play()`:** dos clics reales `xdotool` en el centro del reproductor
    (`(344,248)`, registrados por `document` como `DIV#secondary-info` del skeleton) y dos
    intentos `video.play()` desde el script (a los 2,5 s y 7 s): ambos eventos `play` y
    `waiting` se disparan (`paused=false`, `readyState=0`, `currentTime=0`), pero la
    promesa de `play()` **queda `pending`** (sin resolver ni rechazar; no hay `src` que
    cargar). Sin error de `<video>` ni evidencia de DRM; 18 mensajes de consola
    (`6 Log, 1 Info, 11 Error` repetidos de `ytmainappweb.base_module_set:2427:116 ki`) y
    5 bloqueos de Escudos, igual que S4a.
  - Recursos: carga 3 s **649,86 MiB PSS / 629,51 privada / 81 hilos / 14,55 % CPU**;
    tras clics 3 s **664,12 MiB PSS / 643,76 privada / 79 hilos / 1,32 %** (S4a:
    602,60 MiB / 77 hilos / 18,53 % y 606,57 MiB / 75 hilos / 1,32 %). No hubo 10 s de
    reproducción porque no arranca.
- **Delimitación con vídeo progresivo remoto:** escenario `remote-progressive` con
  `<video>` servido en página local y `src=https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4`
  (H.264, 960×540, 5,055 s): `Complete` en **0,910 s** (S4a 2,787 s, variación de
  red/caché), `readyState=4`, `networkState=1`, `duration=5,055`,
  `videoWidth×Height=960×540`, `currentTime` 0→2,004→2,505→3,005 s, `paused=false`,
  `error=null`, `playErrors=[]`, capturas `screenshots/remote-progressive*.png`; 9/9
  checks OK (también en línea base S4a). El playback local VP9+Opus, H.264+AAC y el
  remoto progresivo funcionan, luego **el bloqueo de YouTube es MSE/API del motor**, no
  de códecs ni de red. No se simuló MSE ni se forzó reproducción de YouTube.

## 4. Audio real aislado (Pulse/PipeWire/ALSA)

- **Disponibilidad en la máquina (sin instalar nada):** `pulseaudio` **no** está
  instalado; sí `pipewire` 1.0.5, `pipewire-pulse`, `pw-cat`, `pw-cli`, `pw-dump`,
  `pactl`, `wireplumber` 0.4.17, `aplay`, `dbus-daemon`, `gst-inspect-1.0`;
  GStreamer tiene `pulsesink` (rank primary+10), `pipewiresink`, `alsasink`,
  `fakesink` y `autoaudiosink`. El escritorio usa PulseAudio (on PipeWire 1.0.5) en
  `/run/user/1000/pulse/native` con sink `alsa_output.pci-0000_00_1f.3.analog-stereo`
  (lectura con `pactl info`/`list short sinks`); **no se tocó ni se usó ese sink**.
- **Sink nulo aislado:** [`s4b/scripts/audio/pipewire-null.conf`](scripts/audio/pipewire-null.conf)
  arranca un PipeWire propio sin `api.alsa`/hardware con un adapter
  `support.null-audio-sink` (`node.name=s4b-null-sink`, `media.class=Audio/Sink`) como
  sink por defecto; el runner añade `dbus-daemon --session` privado (socket en el
  tempdir), `pipewire-pulse` (socket `pulse/native` en el `XDG_RUNTIME_DIR` temporal) y
  `wireplumber` (necesario para enlazar los streams al sink nulo; con `DBUS_SESSION_BUS_ADDRESS`
  aislado y `DBUS_SYSTEM_BUS_ADDRESS` inválido). Todos los procesos llevan
  `JUPITER_S4B_TEST=1`, `HOME`/`XDG` temporales y se limpian por grupo/marcador.
- **Resultado en el shell (`local-vp9-unmuted-audio`, clic real, `muted=false`):**
  video VP9+Opus `readyState=4`, `currentTime=2,964 s`, `paused=false`, `clicks=1`,
  `playResolved=1`, sin errores; durante la reproducción:
  - `pactl info` (aislado): servidor PulseAudio (on PipeWire 1.0.5), socket
    `/tmp/opencode/s4b-home/.../runtime/pulse/native`, `Destino por defecto: s4b-null-sink`.
  - `pactl list short sinks`: `16  s4b-null-sink  PipeWire  float32le 2ch 48000Hz  RUNNING`.
  - `pactl list short sink-inputs`: `41  16  35  PipeWire  s16le 2ch 48000Hz`; detalle:
    `Destino: 16`, `Pausado: no`, `Volumen: front-left/right 100% / 0,00 dB`,
    `application.name = "servo-s2-shell"`, `media.name = "Audio"`,
    `node.rate = "1/48000"`, `media.class = "Stream/Output/Audio"`.
  - Es decir, GStreamer/`pulsesink` del shell conecta y envía audio real al sink nulo
    aislado; **no hay verificación audible en altavoces** (deliberadamente no se usó el
    audio del escritorio). También funciona igual con el binario S4a (línea base).
- **ALSA `type null` (explorado y descartado):** con `ALSA_CONFIG_PATH` apuntando a un
  `asound.conf` temporal con `pcm.!default { type null }`, `gst-launch ... ! alsasink`
  y `! autoaudiosink` quedan colgados (`timeout 6` → rc 124) y el playback del shell se
  queda en `readyState=0`; no se usa en el smoke final. Sin servidor Pulse/pipewire,
  `gst-launch ... ! pulsesink` falla literalmente con
  `ERROR: ... Failed to connect: Conexión rechazada` (`gst_pulseringbuffer_open_device ()`).
- **Error/al cerrar:** el shell sigue emitiendo al cerrar
  `GStreamer-CRITICAL ... gst_bus_set_flushing: assertion 'GST_IS_BUS (bus)' failed`
  (no fatal, salida 0). No se probó audio con hardware/altavoces reales ni 1080p.

## 5. S2d — historial propio por pestaña

Implementado en `s2/src/main.rs`:

- **Estructura por pestaña:** `own_history: Vec<String>` + `own_index: usize` en `Tab`
  (la pila se conserva al dormir porque `Tab` sigue viva; `history_entries`/`history_index`
  nativos se mantienen solo para diagnóstico/log).
- **Actualización:** `notify_url_changed` registra cuando la página ya está `Complete`
  (cambios SPA/hash/`pushState`), y `notify_load_status_changed(Complete)` registra la
  URL final de cada carga; así las redirecciones intermedias y recargas no duplican
  entradas (`own_record` descarta el futuro al navegar, evita duplicados consecutivos y
  no registra si no cambia la entrada actual). Esquemas: `http`, `https`, `file`,
  `jupiter`. En `notify_history_changed` se sincroniza `own_index` solo si la lista
  nativa coincide exactamente con la pila propia (p. ej. `history.back()` desde JS);
  tras dormir/restaurar la lista nativa solo tiene la entrada actual y no pisa la pila.
- **Atrás/adelante:** `navigate_history` mueve `own_index`, actualiza `tab.url` y llama a
  **`webview.load(Url)`** para la URL destino (registra
  `S2_EVENT nav direction=... ok=true source=own_stack can_back=... can_forward=...` y
  `S2_EVENT navigate ... reason=history_back/forward from_index/to_index`); si la pila
  está vacía cae al historial nativo `go_back`/`go_forward`. `can_back`/`can_forward`
  del `S2_STATE` salen de la pila propia (también con la pestaña dormida).
- **Dormir/despertar:** `tab_sleep` emite `history_len=3 history_index=1` desde la pila
  propia; `tab_wake` emite `saved_history_len=3 saved_history_index=1 own_history_len=3
  own_history_index=1 history_restore=own_stack` (antes `metadata_only`). El snapshot de
  `page_state` se sigue restaurando igual.
- **`--restore-session`:** al guardar sesión se escribe un fichero lateral propio del
  shell `<data_dir>/session-history.txt` (no se cambió el formato de `session.txt` de
  `jupiter-core`) con la pila y el índice de cada pestaña incluida; al restaurar solo se
  aplica si la entrada actual coincide con la URL de la pestaña (si no, se reinicia a
  esa URL). Se registra `S2_EVENT session_history_restore` y
  `S2_EVENT own_history ... action=restore`.
- **Pruebas reales (`history-s2d`, 14/14 checks; `history-redirect`, 2/2):**
  1. 2 pestañas; en la pestaña 1 se navega con Ctrl+L y tecleo real A→B→C; estado
     `own_history_len=3 own_history_index=2`, `can_back=true`, `can_forward=false`;
     eventos `own_history` con `urls=<a>,<b>,<c>`.
  2. Alt+Izquierda → B (`own_index=1`, contenido `s4b-history-b`, `can_back/forward=true`);
     Alt+Derecha → C (`index=2`, `can_forward=false`); Alt+Izquierda → B.
  3. Ctrl+2 deja la pestaña 1 inactiva: `tab_sleep tab=1 ... sleeping=true snapshot=true
     snapshot_bytes=39 history_len=3 history_index=1`; en estado dormida
     `own_history_len=3 own_history_index=1 can_back=true can_forward=true`.
  4. Ctrl+1 despierta: `tab_wake ... history_restore=own_stack ...`; carga B y snapshot
     de contenido B; Alt+Izquierda → A, Alt+Derecha → B, Alt+Derecha → C (contenido y
     URLs correctos; `source=own_stack`).
  5. Ctrl+Q (rc 0): `session.txt` con `active=0` y `tab=0 http://.../hist/b`;
     `session-history.txt` con `tab=0 active=1 len=3` y las 3 URLs A/B/C.
  6. Reinicio `--restore-session --no-sleep` en el mismo HOME/XDG:
     `session_restore tabs=1 active=0`, `session_history_restore tabs=1 entries=3`,
     `own_history tab=1 action=restore current=1 len=3`; estado inicial B con
     `own_history_len=3 index=1 can_back/forward=true`; atrás→A y adelante→B→C OK;
     Ctrl+Q rc 0.
  7. `history-redirect`: navegar a `/redirect?to=/hist/b` (302) deja
     `own_history_len=2 own_history_index=1`, URLs `hist/a,hist/b` (sin duplicar
     `/redirect`); Alt+Izquierda vuelve a A.
  - Capturas: `screenshots/history-s2d-after-wake.png`,
    `history-s2d-restored.png` (B restaurada); logs
    `results/history-s2d.json`/`history-redirect.json`.
- **Limitaciones/API:** la pila propia solo registra esquemas http/https/file/jupiter y
  cargas confirmadas en `Complete` (una carga detenida/abortada no se añade); la lista
  nativa de Servo diverge tras despertar/restaurar (queda en 1 entrada y va creciendo con
  cada `load`) y se ignora para atrás/adelante; la sincronización con
  `history.back()` de JS solo ocurre si el historial nativo coincide exactamente con la
  pila propia; el sidecar no persiste pestañas que `session.txt` excluye
  (`jupiter://`/`data:`), igual que la sesión existente; una redirección intermedia no
  se añade (probado); el enlace nativo `go_back`/`go_forward` solo se usa como fallback
  si `own_history` está vacía.

## 6. Recursos y comparación S4b vs S4a

Mismo runner `s4b/scripts/run_s4b.py`, Xvfb aislado `:83`, una pasada por escenario,
`measure.py` con ventana de 2 s (medios) o 3 s (control/GPU/YouTube), valores en MiB;
CPU = % de 1 núcleo. La línea base S4a se ejecutó con el binario copiado
`/tmp/opencode/servo-s2-shell-s4a-bin` y el mismo entorno aislado (sin `own_history` en
esa binario; no aplica a `history-*`).

| Escenario | Binario | Procs / hilos | PSS | RSS | Privada | CPU | `Complete` (s) | `window_ready` (s) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `control` (`jupiter://newtab`) | S4a | 1 / 48 | 257,41 | 285,51 | 241,21 | 0,33 % | 0,243 | 0,181 |
| `control` (`jupiter://newtab`) | **S4b** | 1 / **49** | **275,54** | 303,70 | 259,32 | 9,95 %* | 0,243 | 0,177 |
| `gpu` | S4a | 1 / 48 | 221,88 | — | 205,97 | 3,32 % | 0,909 | — |
| `gpu` (WebGL+WebGPU real) | **S4b** | 1 / **53** | **282,89** | — | 266,48 | 2,98 % | 1,085 | — |
| `local-vp9-opus` | S4a | 1 / 62 | 271,37 | — | 254,83 | 98,30 % | 2,770 | — |
| `local-vp9-opus` | **S4b** | 1 / **63** | **277,99** | — | 261,40 | **98,45 %** | 0,922† | — |
| `local-vp9-unmuted-audio` | S4a | 1 / 61 | 265,27 | — | 249,41 | 92,30 % | 2,801 | — |
| `local-vp9-unmuted-audio` | **S4b** | 1 / **62** | **273,64** | — | 257,74 | **94,32 %** | 2,855 | — |
| `remote-progressive` (H.264 MDN) | S4a | 1 / 66 | 340,92 | — | 319,80 | 163,72 % | 2,787 | — |
| `remote-progressive` (H.264 MDN) | **S4b** | 1 / **67** | **349,66** | — | 329,61 | 162,91 % | 0,910† | — |
| `youtube` (carga, 3 s) | S4a | 1 / 77 | 602,60 | — | 582,50 | 18,53 % | 5,248 | — |
| `youtube` (carga, 3 s) | **S4b** | 1 / **81** | **649,86** | — | 629,51 | 14,55 % | 5,252 | — |
| `youtube` (tras clics, 3 s) | S4a | 1 / 75 | 606,57 | — | 586,48 | 1,32 % | — | — |
| `youtube` (tras clics, 3 s) | **S4b** | 1 / **79** | **664,12** | — | 643,76 | 1,32 % | — | — |

\* Ventana corta con timers/animaciones; ruido alto. † El tiempo a `Complete` de la
página de medios/remota varió entre pasadas (incluye init/escaneo de GStreamer y
red/precarga); no se usa como métrica de rendimiento. `local-h264-aac` S4b midió
310,64 MiB PSS / 290,64 privada / 66 hilos / 94,43 % CPU / `Complete` 2,747 s (S4a S4:
308,73 MiB / 66 hilos / 96,81 %). **Deltas S4b − S4a:** control **+18,13 MiB PSS
(+7,04 %)** y +1 hilo; `gpu` **+61,01 MiB (+27,50 %)** y +5 hilos; `local-vp9-opus`
+6,62 MiB (+2,44 %), +1 hilo, CPU igual; audio +8,37 MiB (+3,16 %), +1 hilo;
`remote-progressive` +8,74 MiB (+2,56 %), +1 hilo; YouTube +47,26 MiB (+7,84 %)/+4
hilos en carga y +57,55 MiB (+9,49 %)/+4 hilos tras clics. El arranque (`window_ready`)
no empeoró (0,177 vs 0,181 s). El sobrecoste se explica por `webgl`/`webgpu` (mozangle,
hilos WebGL/WGPU, contexto llvmpipe y global wgpu/Vulkan iniciado al arrancar) más el
pequeño código de historial propio; la página `gpu` dibuja de verdad y crea contexto
WebGPU, de ahí el mayor delta.

## 7. Regresión S2b/S2c y limpieza

Con el binario S4b, en Xvfb aislado y con los marcadores propios de cada script
(`JUPITER_S2B_TEST=1`/`JUPITER_S2C_TEST=1`, salidas en `/tmp/opencode/s4b-reg-*`):

- `smoke_s2b.py --scenario s2b`: **47/47 checks**, rc 0, `window_ready_run1=0,170 s`,
  `load_complete_run1=0,228 s`.
- `smoke_s2c.py --scenario palette`: **8/8**; `--scenario shields`: **21/21**;
  `--scenario s2c-mp`: **22/22**.
- `smoke_s2c.py --scenario s2c` (mono): dos primeras pasadas **21/22** por el check
  transitorio «3 pestañas despiertas al inicio (sin dormir)» y tercera pasada **22/22**
  (mismo transitorio ya documentado en S4; se midió que con S4a y S4b el evento F10 de
  xdotool se procesa ~1,98 s tras el arranque frente a un `tab_sleep` a ~2,13 s, una
  carrera pre-existente con `--sleep-after-secs 2`, no una regresión funcional de S2d).
- `smoke.py` de S2a sigue desactualizado respecto al título de S2b (no se ejecutó; ya se
  documentó en S4).
- **Limpieza:** `_summary.json` y `_summary_baseline.json` dejan
  `cleanup={"xvfb_stopped":true,"killed_leftovers":[],"remaining_marked":[]}`; 9/9 y 6/6
  salidas 0 (Ctrl+Q), 0 crashes/panics, 0 huérfanos.

## 8. Conclusión y recomendación

- **S4b/S2d (primer slice): logrado y medido.** `webgl`+`webgpu` compilan `--locked` sin
  warnings y dan WebGL1/WebGL2 reales (draw + `readPixels` con llvmpipe) y WebGPU
  operativo a nivel de contexto/adaptador/dispositivo; el historial propio por pestaña
  sobrevive a dormir/despertar y a `--restore-session` con 16/16 checks; se verificó un
  `sink-input` de audio real de GStreamer en un PipeWire/Pulse nulo aislado.
- **Bloqueos que permanecen:** **MSE/`MediaSource` no existe en Servo 0.9.0** (no hay
  forma de activarlo; requeriría implementar/parchear el motor) y YouTube sigue sin
  reproducir; `MediaCapabilities` ausente; el audio solo se verificó contra sink nulo
  aislado (sin altavoces reales); WebGL en Xvfb es software (llvmpipe) y WebGPU solo se
  probó a nivel de adaptador/dispositivo, sin benchmark ni 1080p; VA-API sigue eliminado
  por `servo-media-gstreamer` 0.9.0; DRM/Widevine fuera de alcance.
- **Recomendación: NO promocionar** el shell a `master` como sustituto de CEF todavía.
  El coste de las features es real (+18,6 MiB binario, +1,85 GiB target, +18–61 MiB PSS
  según escenario) y los bloqueos estructurales (MSE/YouTube, DRM, VA-API, audio real de
  escritorio, chrome/descargas nativas) siguen abiertos. Siguientes pasos: decisión sobre
  implementar MSE upstream/parche, política de audio real en escritorio, WebGPU con
  dibujo/benchmark y GPU real, y completar S2d (chrome/popups/descargas).

## 9. Reproducción

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
cd /tmp/opencode/wt-servo2/experiments/servo-shell

# 1) Build release --locked (features media-gstreamer+webgl+webgpu)
S2_BUILD_LOG="$PWD/s4b/results/build-s4b.log" S2_BUILD_TIMEOUT_SECS=4200 \
  bash s2/scripts/build.sh

# 2) Fixtures S4 (los usa el servidor S4b; ignorados por git, hashes en s4/fixtures)
bash s4/scripts/make_fixtures.sh

# 3) Smoke S4b + S2d completo (Xvfb aislado :83, JUPITER_S4B_TEST=1, audio aislado)
python3 s4b/scripts/run_s4b.py --list
python3 s4b/scripts/run_s4b.py

# 4) Línea base S4a (mismo runner; no aplica history-*)
python3 s4b/scripts/run_s4b.py --bin /tmp/opencode/servo-s2-shell-s4a-bin \
  --only control,gpu,local-vp9-opus,local-vp9-unmuted-audio,remote-progressive,youtube \
  --prefix baseline- --summary-file _summary_baseline.json

# 5) Un escenario suelto (p. ej. GPU o historial)
python3 s4b/scripts/run_s4b.py --only gpu
python3 s4b/scripts/run_s4b.py --only history-s2d
```

- **Scripts/páginas:** `s4b/scripts/run_s4b.py` (orquestador, sondas, clics
  `xdotool`, capturas PIL, métricas, audio aislado, limpieza), `fixture_server.py`
  (HTTP Range/206 + `/redirect` 302, sirve páginas S4b/S4/S2 y fixtures S4),
  `audio/pipewire-null.conf`; `s4b/pages/s4b-gpu.html` (WebGL/WebGL2/WebGPU),
  `s4b/pages/hist-{a,b,c}.html`; se reutiliza `s4/pages/s4-media.html`.
- **Resultados:** `s4b/results/*.json` (9 S4b + 6 baseline + `_summary.json`,
  `_summary_baseline.json`, `build.json`), logs `*.log` ignorados por `.gitignore`;
  capturas en `s4b/screenshots/*.png` (14 PNG S4b + 10 baseline, ~2,2 MiB).
