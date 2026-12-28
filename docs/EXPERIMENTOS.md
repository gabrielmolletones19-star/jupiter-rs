# Experimentos de motor web y shell (ramas `experiments/*`)

Documento vivo para seguir las alternativas a CEF **sin tocar `master`**. Regla: nada se
mergea a `master` sin medición (RAM/CPU/procesos/arranque), prueba funcional (códecs, DRM,
sitios reales) y decisión explícita. Gabriel valida Linux en su PC; aquí se anota el avance
para evaluar después.

Criterios de comparación con CEF (referencia en `docs/BENCHMARK.md` y `docs/CODECS.md`):
peso de distribución, arranque, RAM/CPU en reposo y en YouTube 1080p/4K, procesos, códecs
(H.264/AAC/AV1/VP9), DRM, compatibilidad con sitios reales, multiplataforma, esfuerzo de
integración con `EngineBackend`/UI nativa (CEF Views en Windows; en Linux CEF Views no existe
fuera de CEF) y licencias/riesgo de terceros.

## Ramas activas (2026-12-23)

### `experiments/webview2-windows-avances` (Windows, multipestaña + suspensión + descarte 2026-12-28)
- Rama `experiments/webview2-windows-avances` (`3559852`), base `experiments/webview2-windows`
  (`c8e0f45`), crate `experiments/webview2-windows/` con `webview2-com = "=0.39.1"` y
  `windows = "0.62.2"`.
- **Multipestaña** (`56a038d`): varios `ICoreWebView2Controller` en el mismo HWND y barra GDI
  mínima (título, `×`, `+`, activa resaltada), clic para cambiar/cerrar/abrir y atajos
  `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, `Ctrl+Shift+Tab`, `Ctrl+1..9`, `Ctrl+R/F5`, `Alt+←/→`,
  `F12`; cada pestaña con su WebView2, script de inicio, bloqueador y título; `--tab <url>`
  repetible y un target CDP por pestaña. `window.open`/`NewWindowRequested` ya abre pestaña
  nueva activa (`POPUP_NEW_TAB`, probado por CDP).
- **Suspensión de pestañas ocultas** (`3559852`): `SetIsVisible(false)` +
  `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW/NORMAL)` + `ICoreWebView2_3::TrySuspend`/
  `Resume` (readback OK en runtime 159), flag `--no-suspend`; reanudación con F5 y cierre
  limpio (0 procesos restantes). Release **459 776 B (~449 KB)**.
- **Medido en reposo (8 s, perfil temporal)**: 1 pestaña = 7 proc / 328 MiB WS / 159 MiB
  privada; 3 pestañas sin suspender = 9 / 444 MiB WS / 237 MiB privada; 3 pestañas con 2
  ocultas suspendidas = 9 / **378 MiB WS** / 244 MiB privada (−66 MiB WS, −15 %; privada y
  procesos iguales; renderers ocultos bajan de ~53 a 15–16 MiB WS; `TrySuspend` ~5–15 ms).
  Base: exe 409 KB vs ~435 MB CEF; arranque ~0,6 s vs ~1,7 s; códecs H.264/AAC/AV1/VP9
  hardware y DRM PlayReady/Widevine vía Edge; en reposo 7 proc / 327 MiB WS vs CEF 5 / 307 MiB;
  YouTube 4K60 AV1 1103 MiB WS y 0,42 núcleo vs 1289 MiB y 0,24 (menos memoria, +75 % CPU).
- **Descarte real de pestañas ocultas** (`d954b46`, release **474 624 B / ~463 KB**):
  `--tab-mode hide|discard` (por defecto `hide`/suspensión); en `discard` al ocultar se cierra
  el `ICoreWebView2Controller`/WebView (`controller.Close()`), se guardan título y URL
  (`NavigationStarting` + `SourceChanged`) y al volver se recrea con el mismo id, handlers y
  URL (`TAB_RESTORE`/`TAB_RESTORED`). Validado con clics de `+`, cambio/restauración repetida,
  `window.open`, cierre encadenado de activas y salida limpia (0 procesos restantes, 1 target
  CDP a la vez).
- **Medido en reposo (8 s, perfil temporal, página interna)**: 1 pestaña = 7 proc / 335 MiB WS
  / 161 MiB privada; 3 `hide` = 9 / 401 / 246; 3 `discard` = **7 / 338 / 164**; 5 `hide` =
  11 / 428 / 317; 5 `discard` = **7 / 338 / 167**. Con `discard` la memoria queda plana como 1
  pestaña; frente a `hide` con 5 pestañas ahorra **4 procesos, ~90 MiB WS y ~150 MiB privada**
  a cambio de recargar (~0,1–0,3 s) y perder estado JS/scroll/formularios/historial.
- **Pendiente**: restaurar scroll/formulario/estado, descartar también las `--tab` iniciales,
  umbral híbrido por memoria/tiempo, medir con webs reales y comparar 1/3/5 pestañas contra CEF
  en harness aislado (CEF Windows 1 pestaña = 5 proc / 307 MiB WS / 198 MiB privada; CEF
  Linux/Xvfb 3 pestañas = 9 proc / 503,7 PSS / 338,9 privada; referencia externa); revisar el
  interceptor `WebResourceRequested` (vídeos locales quedaron `stalled` en la prueba 2026-12-28);
  sin arrastrar/reordenar, overflow, favicons ni `WM_DPICHANGED`; validar DRM/login reales.
  Probar: `experiments\webview2-windows\target\release\jupiter-webview2-poc.exe --tab-mode discard --user-data "$env:TEMP\wv2-ud" --log "$env:TEMP\wv2.log"`
  (mirar `DISCARD`, `TAB_RESTORE`, `TAB_RESTORED`; comparar con `--tab-mode hide` o `--no-suspend`).
- **Lectura**: mejor candidato Windows-lite por distribución/arranque/códecs; con `discard` la
  RAM ya queda plana (~338 MiB WS con 1/3/5 pestañas, 7 procesos), a costa de recargar; sigue
  sin bajar de CEF en 1 pestaña (7 vs 5 proc, +31 MiB WS) y falta probar webs reales/DRM.

### `experiments/webkitgtk-linux` (Linux, compilada, medida y YouTube 1080p60 con VA-API 2026-12-24)

- Rama `experiments/webkitgtk-linux` (`c05e1a5`, antes `4119b08`/`e4da38b`/`1f2e31f`/`94a2130`): crate
  `experiments/webkitgtk-linux/` con `webkit2gtk 2.0.2` + `gtk 0.18`, `src/main.rs`,
  `pages/fixture.html`, `scripts/measure.sh`, `scripts/run-linux.sh`, `RESULTADOS-LINUX.md`,
  `README.md` y `REPORT.md`.
- **Compilada y ejecutada en Linux Mint 22.2 x86_64** con WebKitGTK 2.52.6, GTK 3.24.41 y Rust
  1.100.1 (Xvfb, OpenGL llvmpipe, perfil temporal). Único arreglo de compilación:
  `WebViewExt::settings(&web_view)` para desambiguar `settings()`; queda un warning de API
  obsoleta (`NavigationPolicyDecisionExt::request`). Binario release **678 784 B**.
- **Mediciones reales (Xvfb, ventana 10–15 s)**:
  - Fixture interno en reposo: **3 procs / 186,4 MiB PSS / 133,4 privada / 3,6 % de un núcleo /
    arranque 1063 ms / 0 huérfanos**.
  - `https://example.com/`: **3 procs / 188,2 MiB PSS / 132,3 privada / 0,0 % / 1154 ms /
    0 huérfanos** (carga `Example Domain`).
  - YouTube (solo carga de página; playback real sin verificar): 4 procs / 789,9 MiB PSS /
    19,3 % / 9735 ms / 0 huérfanos.
  - Códecs GStreamer detectados: `avdec_h264`, `avdec_aac`, `vp9dec`, `av1dec`,
    `vaapidecodebin`, `vah264dec`, `vah265dec`; GPU real no probada (llvmpipe).
- **Sondas JS de la fixture (`1f2e31f`, Xvfb/llvmpipe)**: script de usuario y cosméticos OK
  (`__JUPITER_WK_INIT__=1`, `#AC_ad`/`#cookie-banner` en `display:none`); `MediaSource`
  soporta H.264 (`avc1.640028`), AAC (`mp4a.40.2`), VP9, AV1 y HEVC vía GStreamer del sistema;
  `mediaCapabilities` H.264 1080p60 y AV1 4K60 `supported=true smooth=true`; **WebGL2
  operativo** (render software llvmpipe); **EME no disponible**: ni Widevine ni ClearKey,
  este WebKitGTK 2.52.6 de Ubuntu no expone `navigator.requestMediaKeySystemAccess`.
- **Reproducción real de YouTube (`e4da38b`, 2026-12-24, Xvfb/llvmpipe)**: nuevos
  `--media-probe` (estado de `<video>` + `getStatsForNerds()` cada 2 s), `--window-size`
  y `scripts/test-youtube-linux.py` (clic real con `xdotool`). Big Buck Bunny 4K60
  (`aqz-KE-bpKQ`) **reproduce vídeo real**: VP9 (`vp09.00.51.08`) + audio Opus/E-AC-3,
  `playerState=1`, `currentTime` avanzando y **0 frames perdidos** (720p60: 330 frames;
  720p30: 183; 480p30: 284 en 9,4 s). ABR de YouTube eligió 480p30–720p60 en Xvfb (no
  1080p/4K). Medición reproduciendo (480p30, 1280×860): **4 procs / 859,3 MiB PSS /
  1151,9 MiB RSS / 773,8 MiB privada / 94,4 % de un núcleo (llvmpipe sin GPU/VA-API) /
  0 vivos al cerrar**. Audio negociado pero **sonido audible sin verificar** (entorno sin
  servidor de audio: `[ALSOFT] Failed to connect PipeWire`). Algunas cargas anónimas
  seguidas dieron `videoData.errorCode="auth"` (bot-check de YouTube) y se resolvió
  reintentando; no es fallo de códecs. Atajo espacio de YouTube OK con `xdotool`.
- **Display real X11, 1080p60 (`4119b08`, 2026-12-24, ThinkPad X270 / Intel HD 520)**:
  YouTube (Big Buck Bunny 4K60, perfil persistente, calidad 1080p elegida en YouTube)
  reproduce **1920×1080@60 VP9 (`vp09...303`) + E-AC-3**, 1 frame perdido de 503, con
  **4 procs / 1102,6 MiB PSS / 1439,8 MiB RSS / 999,9 MiB privada / 165,7 % de un núcleo /
  0 vivos al cerrar** (el `WebKitWebProcess` del vídeo suma 956,8 MiB PSS). Frente a CEF
  `master` en la misma máquina (`docs/BENCHMARK.md`): 1080p60 VP9 8 procs/1146 MiB PSS/
  123,6 % CPU; 1080p60 AV1 8 procs/1058 MiB PSS/162,6 % CPU; reposo 8 procs/423 MiB PSS.
  **En 1080p el PSS queda prácticamente empatado** (−43 MiB vs CEF VP9, +45 MiB vs CEF
  AV1); la ventaja grande de WebKitGTK sigue en reposo (~186–227 MiB vs 423 MiB). El CPU
  es mayor (165,7 % vs 123,6 % VP9); comparación no 1:1 (CEF es navegador completo y
  WebKitGTK una PoC mínima; no se verificó uso de VA-API).
- **Optimización H.264 + VA-API (`--force-h264`, `c05e1a5`)**: en la HD 520 (Skylake)
  `vainfo` (iHD/i965) **no expone VA-API para VP9 ni AV1** (sí H.264/HEVC/VP8);
  `msdkvp9dec` rank none y falla; VP9 cae a software (`vp9dec`). `--force-h264` oculta
  VP9/AV1/HEVC a `MediaSource`/`mediaCapabilities` y YouTube elige H.264 (`avc1.64002A`),
  que usa `vah264dec` (confirmado con `GST_DEBUG=GST_ELEMENT_FACTORY:5`). Resultado en
  display real a 1080p60: **4 procs / 953,1 MiB PSS / 1291,9 MiB RSS / 849,5 MiB privada /
  159,1 % de un núcleo / 0 frames perdidos de 537**, frente a VP9 (1102,6 MiB PSS /
  165,7 % / 1 perdido de 503): **−149,5 MiB PSS (−13,6 %)** y −6,6 pp CPU. Vídeo local
  H.264 1080p60 sin YouTube: **3 procs / 197,2 MiB PSS / 31,7 % CPU / 0 de 212** → el
  pipeline VA-API es ligero; el peso de YouTube es su página JS/DOM + búfer MSE (~48 s)
  + compositor. `--hw-accel always` fue peor (1011 MiB / 175,3 % CPU, ABR bajó a 480p60).
  Frente a CEF `master` 1080p60 (VP9 1146 MiB PSS/123,6 % CPU; AV1 1058 MiB/162,6 %):
  WebKitGTK H.264 queda **~105–193 MiB por debajo en PSS** y con CPU similar a CEF AV1;
  trade-off: H.264 comprime peor y en GPUs con VA-API VP9/AV1 conviene usar esos códecs.
- **Lectura**: en reposo la hipótesis de peso/RAM se sostiene con fuerza (3 proc/~186–188 MiB PSS
  frente a la referencia CEF de la misma máquina: 8 proc/423 MiB PSS/0,7 % CPU), los códecs
  H.264/AAC/VP9/AV1/HEVC están presentes y YouTube reproduce 1080p60 real; con H.264+VA-API
  en esta Skylake la RAM a 1080p queda por debajo de CEF, aunque el CPU de YouTube sigue
  siendo alto porque la página/búfer MSE pesan más que el propio pipeline de vídeo. Falta
  4K real, sonido audible, DRM (no hay EME), atajos y paridad de navegador. Sigue siendo el
  candidato más interesante para un modo ligero Linux, con el coste de rehacer la UI (CEF
  Views no existe en WebKitGTK) y de mantener otro motor.
- **Pendiente**: YouTube 4K60 real en display real, sonido audible, atajos interactivos
  F5/F11/F12/Alt+←/→/Ctrl+Q, `--no-cosmetic`, webs reales y decidir si merece un shell GTK
  propio; no se mergea a `master`.

### `experiments/wry-tauri` (Windows + Linux, 1/3/5 pestañas y descarte 2026-12-23/24)
- Rama `experiments/wry-tauri` (`4912ab9`, antes `121206f`), crate `experiments/wry-poc/` con `wry 0.58.2` +
  `tao 0.38.0` (`devtools`), barra HTML + WebViews hijas en el mismo `WebContext`, perfil en
  `%TEMP%\jupiter-wry-poc-profile`, atajos y `--smoke`. Añadido `--tabs 1|3|5|9` con fixtures
  locales (`about:poc-fixture-N`, 500 tarjetas, sin red), barra dinámica, `--policy hide|discard`
  (ocultar vs destruir/recrear la WebView al cambiar de pestaña), `--cycle-tabs`,
  `scripts/medir-memoria.ps1` y captura con 5 pestañas. Descarte+recreación validado con ciclo
  2→3→4→5→1 y salida limpia (0 procesos restantes).
- **Memoria (`hide`, WS / privada)**: 1 pestaña **413,4 / 221,7 MB** (7 WebView2); 3
  **515,3 / 280,1 MB** (9); 5 **631,8 / 342,3 MB** (11); cada pestaña oculta viva ~55 MB WS y
  ~30 MB privada. **`discard` (muestra a 4,2 s)**: 1 **397,4 / 214,0 MB**; 3 **407,1 / 228,1
  MB**; 5 **408,5 / 226,0 MB** (siempre 7 WebView2); con 5 pestañas ahorra **223 MB WS y
  116 MB privada** (la liberación de procesos tarda ~1 s+; a 0,6 s aún quedaban 461,8 MB y
  8 procesos). Arranque 1/3/5 pestañas ~0,71 / 1,11 / 1,35 s; cierre ~30 ms.
- **Hallazgo**: en Windows `with_html` (`NavigateToString`) no ejecuta `<script>` inline; la
  barra va en `chrome.js` inyectado con `with_initialization_script`. El descarte pierde
  estado JS/scroll y obliga a recargar la URL.
- **Linux validado en Xvfb (2026-12-24, `4912ab9`)**: compila sin cambios en Linux Mint 22.2
  con WebKitGTK 2.52.6 + GTK 3.24.41 (vía sysroot local de headers `.deb`, sin `sudo`),
  binario release **923 504 B**; `example.com` carga y `--cycle-tabs` recrea pestañas con
  `rc=0`. Memoria (Xvfb/llvmpipe, 4,2 s, `scripts/medir-memoria-linux.py`):
  `hide` 1/3/5 pestañas = **4/6/8 procs · 243,7/292,5/356,5 MiB PSS · 25,8/19,4/19,9 % CPU**;
  `discard` 1/3/5 = **4 procs · ~227 MiB PSS · ~552 MiB RSS · 21,8–29,6 % CPU** (plano);
  con 5 pestañas `discard` ahorra **129,5 MiB PSS (36 %)** y 4 procesos, 0 vivos al cerrar.
  Arranque: ventana 179–206 ms, barra lista 738–893 ms, 1ª carga 842–950 ms. CPU alto es de
  llvmpipe (sin GPU real). Base 227 MiB vs 186 MiB de la PoC WebKitGTK directa por la barra HTML.
- **Limitaciones**: sin EME/DRM en este WebKitGTK (ni Widevine ni ClearKey), sin Widevine en
  WebView2 y códecs Linux dependen de GStreamer del sistema; `wry` no da intercepción de red
  tipo CEF (adblock requeriría `webview2-com` en Windows y WebKitGTK en Linux, dos códigos);
  `tao` sin widgets (barra en HTML o toolkit aparte); Tauri 2.13.1 añadiría CLI/IPC/plugins/
  updater/bundler pero el motor y la memoria serían los mismos; atajos/DevTools no probados a
  mano; sin captura Linux todavía.
- **Recomendación**: no migrar el navegador completo de CEF a wry/Tauri; sí vale como shell
  ligero (~557 KB, arranque ~0,5 s) y el descarte de pestañas reduce mucho la RAM, pero el
  adblock/DRM/códecs siguen siendo el talón de Aquiles. Probar:
  `experiments\wry-poc\target\release\jupiter-wry-poc.exe --tabs 5 --policy discard --cycle-tabs --close-after-ms 8000`
  y `powershell -NoProfile -ExecutionPolicy Bypass -File experiments\wry-poc\scripts\medir-memoria.ps1 -Tabs 5 -Policy discard`.
  En Linux: `python3 experiments/wry-poc/scripts/medir-memoria-linux.py` (Xvfb/WebKitGTK).

## Ramas experimentales previas (no fusionadas)
- `experiments/webview2-windows` (`c8e0f45`): PoC base de WebView2 Windows (ver arriba).
- `experiments/servo-shell` (`1558324`): laboratorio Servo (motor Rust puro; sin códecs/DRM,
  compatibilidad y rendimiento lejos para uso diario).
- `experiments/servo-clean-build-gabriel-linux`: compilación limpia de Servo en Linux.
- `experiments/egui-shell`: experimento de shell con egui.
- `experiments/cef-flags-gabriel-linux`: pruebas de flags de CEF en Linux.

## Cómo leer los avances de los subagentes
Cada subagente trabaja en su worktree (`..\jupiter-rs-experiments\<rama>`), actualiza su
`README.md`/`REPORT.md`, hace commit y sube su rama `experiments/*`. Al revisar aquí, mirar
la rama remota y su informe; no se copia nada a `master` hasta decidir.
