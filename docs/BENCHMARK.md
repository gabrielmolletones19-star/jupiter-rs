# Benchmark de rendimiento — Jupiter Rust (Linux y Windows)

## Linux — ThinkPad X270 (2026-12-18)

Equipo: ThinkPad X270 (4 hilos, 7,8 GiB RAM, gráficos Intel HD 520 / Skylake, Linux Mint Xfce
con X11). Build: **release** (`cargo build --release`), CEF 158.1.1.

Métricas:

- **PSS** sumado de todos los procesos de cada navegador (reparte la memoria compartida; el RSS
  sumado sobreestima). Se mide leyendo `/proc/<pid>/smaps_rollup`.
- **CPU** en % de **un núcleo** (4 núcleos = 400 %); delta de ticks de `/proc/<pid>/stat` en una
  ventana de 4 s.
- **PSS en reposo** = una pestaña nueva, ventana abierta sin tocar.

## Jupiter Rust (release, display real)

| Escenario | Procesos | PSS | CPU (1 núcleo) | Notas |
|---|---:|---:|---:|---|
| Reposo, pestaña nueva | 8 | 423 MiB | 0,7 % | RSS sumado 928 MiB |
| YouTube 480p AV1 (calidad automática) | 8 | 1036 MiB | 49,7 % | `av01.0.04M.08` |
| YouTube 1080p60 AV1 | 8 | 1058 MiB | 162,6 % | `av01.0.09M.08` |
| YouTube 4K60 VP9 | 8 | 1380 MiB | 276,1 % | `vp09.00.51.08`, 115/497 frames perdidos (~23 %) |
| YouTube 4K pausado | 8 | 1289 MiB | 13,8 % | el renderer conserva la página/decoder |
| YouTube 1080p60 VP9 (AV1 bloqueado) | 8 | 1146 MiB | 123,6 % | misma prueba en display real |

Vídeo usado: Big Buck Bunny 60fps 4K (`https://www.youtube.com/watch?v=aqz-KE-bpKQ`).
Navegación/calidades controladas por CDP (`JUPITER_CDP_PORT`), sin teclado sobre el escritorio.

## Servo 0.9.0 embebido — S0 (Linux/Xvfb, 2026-12-19, experimental)

Rama `experiments/servo-shell`, sin merge ni promoción. Shell mínimo propio
`experiments/servo-shell/s0/` (winit 0.30.13 + crate `servo = "=0.9.0"`, features por
defecto sin `media-gstreamer`, una `WebView`, fixture local/HTTP de 1024×768). Xvfb aislado
1280×800 con Mesa llvmpipe (render software), release `cargo build --release`.
Medición con `s0/scripts/measure.py` (4 s en reposo, `smaps_rollup` + ticks de
`/proc/<pid>/stat`), detalle y comandos en
[`experiments/servo-shell/s0/REPORT.md`](../experiments/servo-shell/s0/REPORT.md).

| Escenario S0 | Procesos | Hilos | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Arranque (load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `file://` fixture (reposo) | 1 | 47 | 235,62 MiB | 262,93 MiB | 215,58 MiB | 4,73 % | 0,187 s |
| `http://127.0.0.1` fixture (reposo) | 1 | 47 | 236,37 MiB | 263,67 MiB | 216,34 MiB | 3,24 % | 0,190 s |
| Local `--multiprocess` (browser + content) | 2 | 54 | 241,60 MiB | 288,55 MiB | 205,62 MiB | 4,73 % | 0,197 s |

Verificación funcional: título/URL/estado de carga; tecleo real con `xdotool` (`input=hola`),
clic en botón (`clicks=1`), rueda (scroll hasta 760 px) y self-test por API (rueda -600 px →
`scrollY=600`, `ImeEvent::Commit("motor")` → `input=motor`); salida 0 sin procesos huérfanos.
Binario release: 159 934 864 bytes (~152,5 MiB), no stripped; build viable con workarounds
locales (`mozjs_sys` precompilado, shim fontconfig, `CPATH` libz-sys); sin build limpio único
ni SpiderMonkey desde fuente medidos aquí. CPU Xvfb varió 3,0–5,7 % en repeticiones.

Frente a la línea base CEF Linux/Xvfb de arriba (6 procesos, ~430–480 MiB PSS / ~314–333 MiB
privada): PSS −45…−51 %, privada −31…−35 % y 1 proceso (2 en multiproceso), pero **no es una
comparación 1:1** todavía: Servo aquí no incluye medios/GPU/WebGL, usa una sola vista y render
software llvmpipe, y CEF no se re-midió en esta sesión. Sirve como base S0 reproducible.

## Servo 0.9.0 embebido — S1 navegación (Linux/Xvfb, 2026-12-19/20, experimental)

Rama `experiments/servo-shell` (sin merge ni promoción). Shell
[`experiments/servo-shell/s1/`](../experiments/servo-shell/s1/) sobre `servo = "=0.9.0"`
(winit 0.30.13, una ventana/rendering context, 1–3 `WebView` vivas: la activa visible con
`show()` y las demás ocultas con `hide()`), fixtures locales/HTTP, barra de dirección Ctrl+L
como overlay interno `data:` y atajos Ctrl+T/W/Tab/R/Q, Alt+Izq/Der. Xvfb 1280×800 aislado,
Mesa llvmpipe, ventana 1024×768, release. Medición con el mismo protocolo que S0
(`s1/scripts/measure.py`, 2 s de espera tras cargar todas las pestañas y ventana de 4 s;
`--tabs N` con la misma fixture local en N pestañas vivas; salida natural). Detalle,
comandos y salidas reales en
[`experiments/servo-shell/s1/REPORT.md`](../experiments/servo-shell/s1/REPORT.md).

| Escenario S1 | Procesos | Hilos | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Arranque (load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 pestaña | 1 | 47 | 236,78 MiB | 263,40 MiB | 216,28 MiB | 1,49 %* | 0,172 s |
| 3 pestañas | 1 | 49 | 243,63 MiB | 271,64 MiB | 222,75 MiB | 0,75 %* | 0,207 s |
| 1 pestaña `--multiprocess` | 2 | 54 | 241,93 MiB | 288,24 MiB | 205,19 MiB | 3,24 %* | 0,198 s |
| 3 pestañas `--multiprocess` | 4 | 84 | 261,02 MiB | 405,07 MiB | 194,21 MiB | 0,0 %* | 0,216 s |

\* CPU Xvfb ruidosa: en una repetición real (`s1/results/repeats.json`) el rango fue
0,75–2,24 % con 3 pestañas en un proceso, 1,49–5,98 % con 1 pestaña, 2,74–3,24 % y
0,0–2,98 % en multiproceso; PSS/privada variaron ±~2 MiB. En `--multiprocess` Servo creó
un proceso de contenido por pestaña (~22–25 MiB PSS y 15 hilos cada uno; 3 pestañas = raíz
+ 3 contenidos), mientras que en un proceso las 3 WebViews añaden solo +6,85 MiB PSS /
+2 hilos sobre 1 pestaña. Frente a S0 (1 pestaña: 235,62 MiB PSS, 215,58 privada, 47
hilos, 0,187 s) el sobrecoste de la shell multitab es ~+1 MiB PSS con una pestaña.

Verificación funcional en Xvfb aislado con `xdotool` (`s1/scripts/smoke.py --scenario all`,
6 escenarios OK, 31/31 comprobaciones en `nav` y `nav-mp`, salida 0 y 0 huérfanos): carga
`file://`, HTTP `127.0.0.1` y páginas internas `data:`; barra de dirección Ctrl+L (overlay
visible con `<input>` real; Enter/Escape por `document.title`) navega a HTTP y a ruta local;
atrás/adelante (`Alt+Izq/Der`, con restauración de historial) y recarga (`Ctrl+R`);
teclado/ratón/rueda (`input=hola`, `clicks=1`, `scrollY=760`); 3 pestañas vivas simultáneas
(HTTP + `data:` + `file://`), cambio con Ctrl+Tab/Ctrl+Shift+Tab/Ctrl+2 con foco/teclado en
la activa, cierre con Ctrl+W y salida limpia con Ctrl+Q o cerrando la última pestaña;
`--multiprocess` también verificado con procesos `--content-process`.

Frente a la línea base CEF Linux/Xvfb (6 procesos, ~430–480 MiB PSS / ~314–333 MiB privada
en nueva pestaña; 9 procesos, 503,7 MiB PSS / 338,9 MiB privada con 3 pestañas despiertas
en la medición de Memory Saver): S1 3 pestañas en un proceso da −51,6 % PSS / −34,3 %
privada y 4 procesos (−48,2 % PSS / −42,7 % privada) en multiproceso. **No es una
comparación 1:1**: shell mínimo sin medios/GStreamer/WebGL/GPU real (llvmpipe), fixtures
estáticas simples, chrome propio mínimo y CEF no se re-midió en esta sesión. Binario
release S1: 159 929 872 bytes (152,52 MiB), no stripped; build con workarounds de S0
(ver incidencia de `CARGO_TARGET_DIR` canónico en `s1/REPORT.md`).

## Servo 0.9.0 embebido — S2a núcleo compartido `jupiter-core` (Linux/Xvfb, 2026-12-20, experimental)

Rama `experiments/servo-shell` (sin merge ni promoción). Shell
[`experiments/servo-shell/s2/`](../experiments/servo-shell/s2/) (`servo-s2-shell`, crate
nuevo partiendo de S1) que depende de `crates/jupiter-core` por path y usa de verdad
`jupiter_core::config` (`load`/`save`, `Session`/`read_session`/`write_session`,
`normalize_*`, `search_url`) y el esquema interno `jupiter://` registrado con
`ProtocolRegistry`/`ProtocolHandler` de Servo 0.9.0 (`jupiter://newtab` y
`jupiter://settings` con formulario GET que guarda `config.txt` y recarga). Xvfb aislado
1280×800, Mesa llvmpipe, ventana 1024×768, release con build limpio normal (clang 18,
`env -i`, `PKG_CONFIG=/usr/bin/pkg-config`, target propio, `CARGO_BUILD_JOBS=2`, sin shims).
Detalle, comandos y salidas reales en
[`experiments/servo-shell/s2/REPORT.md`](../experiments/servo-shell/s2/REPORT.md).

| Métrica S2a | Resultado |
|---|---|
| Build limpio normal (clang 18, target propio) | **24:39,32** · target 3151,5 MiB (3,08 GiB) · binario 159 918 920 B (152,51 MiB) · sha256 `6d21157e…c1d8c613` · 0 warnings · RSS máx 3 915 136 kB |
| 1 pestaña `jupiter://newtab` (reposo, 2 s + ventana 4 s) | 1 proceso / 47 hilos / **241,02 MiB PSS** / 280,62 RSS / 227,59 privada / 53,03 compartida / **0,0 % CPU** (repetición: 239,27 PSS / 225,79 privada) |
| 1 pestaña `jupiter://newtab` `--multiprocess` | 2 procesos / 54 hilos / **244,99 MiB PSS** / 304,69 RSS / 215,18 privada / 89,50 compartida / **0,0 % CPU** (repetición: 243,59 PSS / 214,00 privada) |
| Arranque 1 pestaña newtab (`window_ready` / `load Complete`) | 0,165 s / 0,171 s (mp 0,168 / 0,202; rango repeticiones 0,164–0,169 / 0,171–0,202) |

Smoke real en Xvfb aislado con `xdotool` (`s2/scripts/smoke.py --scenario all`):
**`s2a` y `s2a-mp` OK con 27/27 checks cada uno**, 43 llamadas `xdotool`, salida 0 y
0 huérfanos (procesos propios con marcador `JUPITER_S2_TEST=1`), logs sin errores/crashes.
Flujo verificado: arranque sin URL en `jupiter://newtab` (título/DOM/buscador con
`search_url()`); Ctrl+L a `jupiter://settings`; cambio por UI de acento/fondo/buscador con
radios + botón Guardar (GET); `config.txt` escrito en `XDG_DATA_HOME` temporal con
`accent=blue`, `page_theme=ocean`, `search_engine=duckduckgo`; persistencia tras reinicio
(newtab y formulario de settings); apertura de 3 pestañas (interna `jupiter://settings` +
`file://` + HTTP local); `Ctrl+Q` guarda `session.txt` solo con http(s)/file (sin
`jupiter://`/`data:`) y `--restore-session` reabre las 2 pestañas y el índice activo;
también con `--multiprocess`. Hallazgo API: el envío GET nativo de un `<form
action="jupiter://...">` no disparó el `ProtocolHandler` en Servo 0.9.0 y se resolvió con
un listener `submit` que navega por `location.href` a la misma URL GET.

Frente a S1 (1 pestaña local: 236,78 MiB PSS / 216,28 privada / 47 hilos; mp 241,93 /
205,19 / 2 procs), S2a añade ~+2–4 MiB PSS por la página interna y la config/sesión en
Rust; sigue en 1 proceso / 47 hilos en mono y 2 / 54 en multiproceso. Sin cambios en
medios/GPU real (llvmpipe), sin `page_theme` compartido ni `page_state` todavía: **no es
comparable 1:1 con CEF** y S2 sigue `[ ]` (falta S2b: page_theme/history/bookmarks/
shields/palette/juegos/restaurar snapshot).

## Servo 0.9.0 — S2b núcleo ampliado en shell (Linux/Xvfb, 2026-12-21, experimental)

Rama `experiments/servo-shell` (sin merge ni promoción): `s2/` (`servo-s2-shell`) sustituye
sus plantillas propias por páginas de `jupiter-core` (`newtab`, `settings`, `history`,
`bookmarks`, `downloads`, `games`, `palette` y extras `shields`/`passwords`/`profiles`/
`updates`) con `page_theme` y marca `RUST · SERVO`; historial/marcadores/config/sesión se
persisten en el data dir temporal con el núcleo y el shim JS común resuelve las acciones
`https://jupiter.invalid/...` al esquema `jupiter://`. Build limpio normal con clang 18 y
target propio; Xvfb aislado 1280×800, Mesa llvmpipe, ventana 1024×768, release. Detalle,
comandos y salidas reales en
[`experiments/servo-shell/s2/REPORT-S2B.md`](../experiments/servo-shell/s2/REPORT-S2B.md).

| Escenario S2b (`jupiter://newtab`, Xvfb) | Procs | Hilos | PSS | RSS | Privada | Compartida limpia | CPU | Arranque window_ready/load |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| Monoproceso | 1 | 47 | **257,02 MiB** | 287,57 MiB | 236,25 MiB | 51,32 MiB | 0,0 % | 0,175 s / 0,225 s |
| Monoproceso (repetición) | 1 | 47 | 254,87 MiB | 285,41 MiB | 234,12 MiB | 51,29 MiB | 0,0 % | 0,172 s / 0,244 s |
| `--multiprocess` | 2 | 54 | **261,40 MiB** | 312,03 MiB | 224,27 MiB | 87,76 MiB | 3,98 %* | 0,180 s / 0,240 s |
| `--multiprocess` (repetición) | 2 | 54 | 261,44 MiB | 311,55 MiB | 224,88 MiB | 86,67 MiB | 0,0 %* | 0,185 s / 0,242 s |

- **Build limpio normal (clang 18, `env -i`, `--locked`, target propio, jobs=2):** 34:37,37
  de pared, target 3207,0 MiB (3,13 GiB), binario **161 830 768 B (154,33 MiB)** sha256
  `07ca8fe7…c01c`, 0 warnings. Frente a S2a: +9:58 y +1,82 MiB por `adblock`/`ureq`/…
  (núcleo ampliado) y target vacío.
- **Smoke real en Xvfb aislado (`s2/scripts/smoke_s2b.py --scenario all`):** `s2b` y
  `s2b-mp` **47/47 checks** cada uno, 144 llamadas `xdotool`, salida 0 y 0 huérfanos
  (`JUPITER_S2B_TEST=1`). Verifica newtab/settings/history/bookmarks/downloads/games/
  palette (`TabItem` reales y acción Historial) y extras shields/passwords/profiles con
  render de `jupiter-core`; `config.txt`, `history.txt` (2 visitas B/C con título),
  `bookmarks.txt` (Ctrl+D alta/baja/alta), `session.txt` (file+HTTP, sin `jupiter://`),
  `--restore-session` y persistencia de config/historial/marcadores tras reinicio.
- **Frente a S2a:** +16,0 MiB PSS/+8,7 privada en mono (241,02 → 257,02 / 227,59 →
  236,25 MiB) y +16,4 PSS/+9,1 privada en mp (244,99 → 261,40 / 215,18 → 224,27 MiB);
  mismos 1 proceso/47 hilos (2/54 mp) y 0,0 % CPU en mono (mp 0–3,98 % ruidosa). PSS
  entre pasadas 254,87–259,15 MiB mono y 260,03–265,80 MiB mp. El sobrecoste se explica
  por el núcleo ampliado enlazado (binario +1,82 MiB) y la página newtab compartida más
  rica (widgets/DOM/CSS/JS), no por procesos/hilos extra. Sigue **sin comparación 1:1 con
  CEF** (sin medios/GPU real, Xvfb llvmpipe, sin chrome persistente); S2c pendiente:
  bloqueo real de Escudos, descargas nativas, `page_state`/Memory Saver, chrome
  persistente/popups/animación y S3 (matriz de webs reales).

## Servo 0.9.0 — S2c Memory Saver y Escudos reales (Linux/Xvfb, 2026-12-21, experimental)

Rama `experiments/servo-shell` (sin merge ni promoción): `s2/` (`servo-s2-shell`) añade
Memory Saver real con `jupiter_core::page_state` (snapshot JS, cierre de la `WebView` al
soltar el último handle, recreación con `WebViewBuilder` y `restore_script` tras
`LoadStatus::Complete`; `--sleep-after-secs`/`--no-sleep` y config de core) y Escudos
reales con `WebViewDelegate::load_web_resource` + `Shields::should_block` +
`intercept(...).cancel()`, contadores/allowlist en `jupiter://shields` e inyección
cosmética/cookies/`YT_ADBLOCK_SCRIPT` al `HeadParsed`. Descargas nativas quedan sin API
pública en Servo 0.9.0. Detalle, APIs literales y comandos en
[`experiments/servo-shell/s2/REPORT-S2C.md`](../experiments/servo-shell/s2/REPORT-S2C.md).

Build release `--locked` con clang 18.1.3, `env -i`, 0 warnings: binario **162 175 584 B
(154,66 MiB)** sha256 `4f670602…ca44`; compilación registrada 6:32,90 tras invalidar
artefactos release con un `cargo check` previo en el mismo target (no-op posterior 2,03 s).
Smoke Xvfb aislado (`smoke_s2c.py --scenario all`, marcador `JUPITER_S2C_TEST=1`, Xvfb
1280×800, ventana 1024×768, fixtures locales): **128/128 checks** (`s2c`/`s2c-mp` 22/22,
`shields`/`shields-mp` 21/21, `palette` 8/8, `measure-sleep` 16/16, `measure-sleep-mp`
18/18), 0 huérfanos, 0 crashes, salida 0. Verifica dormir 2 de 3 pestañas y restaurar
formulario+scroll (`gato`/`1216px`, `perro`/`760px`), sesión con pestañas dormidas y
`--restore-session --no-sleep`, bloqueo real de `/ads/banner_s2c.js` y
`/ad-banner-s2c.png` sin hits en el servidor local, allowlist on/off, ocultación de
`#cookie-banner` y poda de `adPlacements`/`adSlots` por `YT_ADBLOCK_SCRIPT` en fixture.

Medición Memory Saver (mismo protocolo S0/S1/S2: Xvfb 1280×800, Mesa llvmpipe, ventana
1024×768, release, fixture local con input/scroll, 3 pestañas, 2 repeticiones; 2 s
despiertas / 3 s con las 2 inactivas dormidas tras 8 s sin actividad):

| Escenario S2c (3 pestañas) | Procs | Hilos | PSS | RSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|---:|---:|
| Monoproceso, despiertas (rep1 / rep2) | 1 / 1 | 49 / 49 | **251,42 / 252,83 MiB** | 280,72 / 281,96 MiB | 231,46 / 232,88 MiB | 0,0 / 0,0 % |
| Monoproceso, 2 dormidas (rep1 / rep2) | 1 / 1 | 47 / 47 | **249,84 / 251,26 MiB** | 277,30 / 278,85 MiB | 230,15 / 231,54 MiB | 0,0 / 0,0 % |
| Δ mono | 0 | **−2** | **−1,58 / −1,57 MiB (−0,63 %)** | −3,42 / −3,11 MiB | −1,31 / −1,34 MiB | — |
| `--multiprocess`, despiertas (rep1 / rep2) | 4 / 4 | 84 / 84 | **270,32 / 269,03 MiB** | 424,66 / 424,34 MiB | 198,54 / 196,41 MiB | 0,0 / 0,5 % |
| `--multiprocess`, 2 dormidas (rep1 / rep2) | 2 / 2 | 54 / 54 | **248,20 / 247,01 MiB** | 296,11 / 295,26 MiB | 211,71 / 210,26 MiB | 0,33 / 0,33 % |
| Δ multiproceso | **−2 (−50 %)** | **−30 (−35,7 %)** | **−22,12 / −22,02 MiB (−8,18 %)** | −128,55 / −129,08 MiB | +13,17 / +13,85 MiB | ruidosa |

- **Mono:** dormir 2 pestañas libera 2 hilos y ~1,6 MiB PSS por repetición; el asignador
  del proceso único retiene parte de las páginas de una fixture diminuta, así que el
  ahorro de PSS es modesto. **Multiproceso:** al soltar las 2 `WebView` se cierran sus 2
  procesos de contenido: 4→2 procesos, 84→54 hilos, PSS −8,2 % y RSS −129 MiB; la privada
  sube ~+13 MiB porque las páginas compartidas pasan a contabilizarse en menos procesos
  (PSS reparte la memoria compartida).
- **Referencia CEF Memory Saver v3 en Xvfb (aportada, no remedida en esta sesión):**
  9 procesos / 503,7 MiB PSS → 7 procesos / 462,6 MiB (−2 procesos, −41,1 MiB, −8,2 % PSS).
  Servo multiproceso reproduce el mismo patrón relativo (−2 procesos, −8,2 % PSS) sobre
  una base mucho menor (4/270 MiB → 2/248 MiB), pero **no es comparable 1:1**: shell
  mínimo, fixture local diminuta, sin medios/GPU real ni chrome persistente. El script
  `YT_ADBLOCK_SCRIPT` se probó en fixture local (no contra YouTube real) y las descargas
  nativas siguen pendientes por falta de API pública en Servo 0.9.0.

## Servo 0.9.0 — S3 matriz de webs reales (Linux/Xvfb, 2026-12-22, experimental)

Rama `experiments/servo-shell` (base `965e3e2`, sin merge ni push): `s3/` mide **15
escenarios** con el mismo binario `servo-s2-shell` de S2c (sin cambios de Rust; 162 175 584 B,
sha256 `4f670602…ca44`) en Xvfb aislado (:85, 1280×800, llvmpipe, ventana 1024×768),
`HOME`/XDG bajo `/tmp/opencode/s3-home`, marcador `JUPITER_S3_TEST=1`, limpieza solo por
grupo propio/marcador en `/proc/<pid>/environ`. Scripts: `s3/scripts/matrix.py`,
`fixture_server.py`, `measure.py` adaptado de S2; resultados en `s3/results/*.json` y
`_summary.json`; 15 capturas en `s3/screenshots/*.png` (~1,8 MiB). Detalle, comandos y
limitaciones en
[`experiments/servo-shell/s3/REPORT.md`](../experiments/servo-shell/s3/REPORT.md).

| Escenario S3 | Categoría | Carga | Tiempo a `Complete` | Procs/Hilos | PSS | Privada | CPU 3 s* | Notas / causa |
|---|---|---|---:|---|---:|---:|---:|---|
| `jupiter://newtab` (control) | control | OK | 0,204 s | 1 / 47 | 255,75 MiB | 235,06 MiB | 78,3 % | Control del shell; sonda OK |
| `local-heavy` | local JS | OK | 0,302 s | 1 / 48 | 241,50 MiB | 219,62 MiB | 231,3 % | 1200 nodos JS, canvas, fetch; 86 561 chars; 0 errores |
| `local-heavy-mp` | local JS | OK | 0,300 s | **2 / 55** | 254,49 MiB | 216,64 MiB | 230,8 % | `--multiprocess`; hijo ~64,7 MiB PSS |
| `local-login` | login local | OK | 0,160 s (form) / 2,915 s (`/welcome`) | 1 / 48 | 241,77 MiB | 221,13 MiB | 0,0 % | `xdotool` real; POST+303+cookie HttpOnly; sonda post-login; todas las checks OK |
| Wikipedia ES `/wiki/Rust` | referencia | OK | 2,167 s | 1 / 51 | 288,93 MiB | 268,32 MiB | 193,8 % | 107 enlaces, 15 scripts; 2 warns `IntersectionObserver` |
| GitHub (`github.com`) | desarrollo | **parcial** | timeout 30 s (solo `HeadParsed`) | 1 / 48 | 461,01 MiB | 437,73 MiB | 218,0 % | Cabecera/footer visibles, hero en blanco; 3 errores `IntersectionObserver`; sin `post_load` |
| Hacker News | noticias | OK | 2,509 s | 1 / 48 | 230,11 MiB | 209,59 MiB | 0,0 % | Portada completa; 199 enlaces, 0 errores |
| Google Docs | productividad | **parcial** (login) | 4,059 s | 1 / 75 | 340,87 MiB | 319,92 MiB | 6,6 % | Redirige a `accounts.google.com`; login público limpio; editor no probado |
| YouTube Big Buck Bunny | medios | **parcial** | 8,145 s | 1 / 53 | 566,95 MiB | 546,11 MiB | 54,6 % | Página carga; `<video>` readyState 0/networkState 0/error null/src vacío/0×0 tras 7 s; texto de error del player; 11 errores; 5 bloqueos Escudos; sin `media-gstreamer` |
| MercadoLibre AR | comercio | OK (salvedades) | 5,381 s | 1 / 146 | 549,47 MiB | 528,09 MiB | 88,1 % | Render completo sin captcha; 74 imágenes; `IntersectionObserver`/`ResizeObserver`; popup Google One Tap; 1 bloqueo |
| AliExpress | comercio | **parcial** | 7,548 s | 1 / 64 | 581,68 MiB | 559,85 MiB | 180,6 % | Redirige a `es.aliexpress.com`; imágenes de producto en hueco; 132 errores `fetchStart hasn't been implemented`; 4 bloqueos |
| Reddit | red social | **parcial** | 0,536 s / 3,639 s | 1 / 68 | 340,88 MiB | 320,23 MiB | 148,8 % | Challenge JS resuelto; feed real con imágenes; 15 errores `IntersectionObserver`; primera sonda vacía |
| Mastodon | red social | **fallo** | 1,996 s | 1 / 50 | 309,38 MiB | 288,66 MiB | 52,1 % | `Complete` pero pantalla de error de compatibilidad; `indexedDB`/`IntersectionObserver` ausentes |
| OpenStreetMap | web app JS | OK | 1,140 s / 2,906 s | 1 / 69 | 338,23 MiB | 317,49 MiB | 128,6 % | Mapa Leaflet con teselas y panel; 2 errores `IntersectionObserver` de Turbo |
| Excalidraw | web app JS | **parcial** | 3,953 s | 1 / 59 | 340,35 MiB | 319,90 MiB | 0,0 % | UI y 2 canvas cargan; `indexedDB` ausente (7 errores) rompe persistencia local; `TypeError n.add` |

\* CPU de ventana corta (3 s) inmediatamente tras cargar con timers/animaciones/Xvfb
llvmpipe; no comparable con reposo S0/S2a ni con CEF. **0 crashes, 0 huérfanos, 15/15
salidas 0**; limpieza verificada (`xvfb_stopped=true`, sin restos con marcador). El
timeout de GitHub se repitió con 30 s (mismo resultado: solo `HeadParsed`).

- **Login local real:** `xdotool` (19 llamadas) rellenó `s3user` / `s3pass-correcta` con
  clic+teclado en el fixture HTTP propio; clic en Entrar a 2,837 s → `POST /login` con
  cuerpo exacto `username=s3user&password=s3pass-correcta` → 303 a `/welcome` +
  `Set-Cookie: s3_session=…; HttpOnly; SameSite=Lax` → `/welcome` autorizado y título «S3
  Login OK»; `fetch('/api/client-probe')` registrado con `cookieVisible=""`; 6 peticiones,
  todas las checks OK.
- **YouTube:** `Complete` en 8,145 s, 175 recursos, pero `<video>` único con
  `readyState=0, networkState=0, error=null, src="", videoWidth/Height=0, duration=null`
  tanto en la sonda al `Complete` como en la diferida a 7 s; texto visible «No puedes
  reproducir este video en tu navegador. 0:00 / 9:57». Causa: binario S2 compilado sin
  `media-gstreamer` (`servo-media-dummy`), no red ni crash. Sin reproducción inventada.
- **Fallos y APIs ausentes:** `IntersectionObserver is not defined` domina GitHub,
  Reddit, Wikipedia, YouTube, OSM, MercadoLibre y Mastodon; `indexedDB is not defined`
  rompe Mastodon y la persistencia de Excalidraw; `ResizeObserver` aparece en
  MercadoLibre; `PerformanceNavigationTiming.fetchStart` no implementado explica 132
  errores de AliExpress. `--post-load-js` solo se evalúa una vez (primer
  `Complete`/`Stopped`), así que Reddit/OSM capturaron el estado intermedio y el estado
  final se verificó con F9 + captura.
- **Limitaciones:** Xvfb/llvmpipe sin GPU ni medios; una pasada por escenario; sin
  HAR/DevTools; sin cuentas reales ni pruebas funcionales profundas (compras, edición
  Docs, dibujo Excalidraw, etc.); no comparable 1:1 con CEF. `curl` con UA por defecto
  recibió 403 en MercadoLibre, pero el UA de Servo cargó la portada completa sin captcha.
- **Siguiente:** **S4 — Medios/GPU** (recompilar con `media-gstreamer`/FFmpeg, probar
  YouTube H.264/AAC y VP9/AV1 con `readyState`/`videoWidth`/audio reales, VA-API/GPU,
  WebGL/WebGPU, APIs faltantes y DRM fuera de alcance) y después S2d (chrome persistente,
  popups/animación, `EngineBackend`, descargas sin API).

## Servo 0.9.0 — S4 medios/GPU (Linux/Xvfb, 2026-12-22, experimental)

Rama `experiments/servo-shell` (sin merge ni push): `s2/` habilita
`servo = { version = "=0.9.0", features = ["media-gstreamer"] }` conservando defaults;
`Cargo.lock` suma 39 crates (`gstreamer` 0.25.4, `glib` 0.22.11,
`servo-media-gstreamer{,-render,-render-unix}` 0.9.0, `system-deps`, etc.). Build release
`--locked` con clang 18 (`env -i`, `CC=clang`, `CXX=clang++`,
`PKG_CONFIG=/usr/bin/pkg-config`, jobs=2, target existente): **17:32.36**, RSS máx
3 893 652 kB, **0 warnings/0 errores**; binario **163 257 648 B (155,69 MiB)**, sha256
`4b5c26b9…a41f63`, **+1,03 MiB (+0,67 %)** frente a S2c (162 175 584 B / 154,66 MiB);
`s2/target` 5,08 GiB (+1,5 GB). GStreamer del sistema **1.24.2** con plugins
base/good/bad/ugly/libav. Detalle, comandos y limitaciones en
[`experiments/servo-shell/s4/REPORT.md`](../experiments/servo-shell/s4/REPORT.md),
`results/build.json` y `s4/results/*.json`.

**Playback local real** (clips deterministas 320×240@15, 4 s, HTTP Range/206; Xvfb aislado
:84, `JUPITER_S4_TEST=1`, `HOME`/XDG bajo `/tmp/opencode/s4-home`, 8 escenarios S4 + 8 de
línea base, 0 crashes/0 huérfanos/16 salidas 0):

| Escenario local | Códec/contenedor | Modo | `readyState` | `videoW×H` | `duration` | `currentTime` (s) | Checks | PSS / privada / hilos / CPU 2 s |
|---|---|---|---:|---|---:|---|---|---|---|
| `local-vp9-opus` | WebM VP9+Opus | autoplay muted | 4 | 320×240 | 4,017 s | 0 → 1,003 → 3,509 | 9/9 OK | 276,04 MiB / 259,37 / 63 / **98,44 %** |
| `local-vp8-vorbis` | WebM VP8+Vorbis | autoplay muted | 4 | 320×240 | 4,011 s | 0 → 1,003 → 3,507 | 9/9 OK | 273,92 MiB / 257,22 / 65 / **97,21 %** |
| `local-h264-aac` | MP4 H.264 Constrained Baseline+AAC | autoplay muted | 4 | 320×240 | 4,032 s | 0,502 → 1,002 → 3,507 | 9/9 OK | 308,73 MiB / 290,12 / 66 / **96,81 %** |
| `local-vp8-click` | WebM VP8+Vorbis | clic real, muted | 4 | 320×240 | 4,011 s | 0 pausado → 0,502 → 3,008 | 11/11 OK | 272,98 MiB / 256,30 / 65 / **95,25 %** |
| `local-vp9-unmuted` | WebM VP9+Opus | clic real, `muted=false` | 4 | 320×240 | 4,017 s | 0 pausado → 0,503 → 3,008 | 11/11 OK | 273,23 MiB / 256,56 / 63 / **95,19 %** |

- Todos con `error=null`, `paused=false`, `playErrors=[]`, eventos
  `loadedmetadata/loadeddata/canplay/canplaythrough/playing`, capturas con barras SMPTE
  reales (`s4/screenshots/local-*.png`). Línea base S3 sin medios: `readyState=0`,
  `duration=null`, 0×0, `currentTime=0`, sin avance. `local-vp8-click` y
  `local-vp9-unmuted` parten de `paused=true,currentTime=0` y un clic real `xdotool` sobre
  `[data-probe="play"]` deja `clicks=1`, `playResolved=1` y `currentTime` avanzando.
- **Audio:** en Xvfb sin Pulse/ALSA el shell registra
  `[ALSOFT] (EE) Failed to connect PipeWire event context (errno: 112)` y al cerrar
  `GStreamer-CRITICAL ... gst_bus_set_flushing ...` (no fatal); `gst-launch` muestra
  `Failed to connect: Connection refused` de `pulsesink` y cae a `fake-audio-sink`;
  `GST_AUDIO_SINK=fakesink` no evita el intento de Pulse. `muted=false` reproduce sin error
  en el shell, pero **no hay audio audible verificable** en Xvfb.
- **YouTube real (`watch?v=YE7VzlLtp-4`):** `Complete` en 5,445 s (base 8,327 s); `<video>`
  sigue con `readyState=0`, `networkState=0`, `error=null`, `src=""`, `paused=true`,
  `currentTime=0`, `duration=null`, 0×0 antes y tras **2 clics reales** en `(344,248)`;
  texto literal «No puedes reproducir este video en tu navegador. Más información 0:00 /
  9:57»; 18 mensajes consola (5 Log, 1 Info, 11 Error repetidos de
  `base_module_set:2427:116 ki`), 5 bloqueos de Escudos; captura
  `s4/screenshots/youtube.png`. `MediaSource`, `ManagedMediaSource` y
  `navigator.mediaCapabilities` son `undefined`; `canPlayType` devuelve `"probably"` para
  VP9/VP8/H.264/AV1+AAC. Los códecs locales funcionan, pero el player no elige fallback
  progresivo y no recibe `src`: bloqueo por MSE/API del motor (sin error de `<video>` ni
  evidencia de DRM). Recursos del intento: 614,30 MiB PSS / 78 hilos / 18,54 % CPU (3 s de
  carga) y 620,75 MiB PSS / 76 hilos / 1,65 % (3 s tras clic; no hubo 10 s de reproducción
  porque no arrancó), frente a 570,16 MiB / 53 hilos / 21,43 % y 576,18 MiB / 52 hilos /
  1,98 % del binario sin medios.
- **WebGL/WebGPU/GPU y VA-API:** `canvas.getContext("webgl"|"webgl2"|"webgpu")` devuelve
  `null`; `navigator.gpu` es `undefined` (features `webgl`/`webgpu` de `servo` 0.9.0 no
  activadas en los defaults; S4 solo añadió `media-gstreamer`). Xvfb usa llvmpipe (software).
  Además `servo-media-gstreamer` 0.9.0 elimina explícitamente los plugins `va`/`vaapi` en
  Linux (`registry.remove_plugin`), por lo que **VA-API no se expone**; la CPU de ~95–98 %
  de un núcleo en playback 320×240@15 confirma software. No se asume aceleración por
  hardware ni se midió 1080p/GPU real.
- **Coste antes/después (mismo runner/Xvfb):** `jupiter://newtab` 253,75 → 258,42 MiB PSS
  (+4,67 MiB, +1,84 %), 47→48 hilos, carga 0,358→0,237 s y `window_ready` 0,220→0,141 s;
  `gpu` 210,36→215,44 MiB PSS (48 hilos); `local-*` sin medios ~250,72–253,50 MiB PSS /
  47 hilos / CPU 6,9–7,4 % → con playback 272,98–276,04 MiB (VP8/VP9) y 308,73 MiB
  (H.264+AAC), 63–66 hilos y 95,19–98,44 % de 1 núcleo en ventana de 2 s. `Complete` de la
  página de medios ~2,8 s (vs ~0,26 s; incluye init/escaneo GStreamer y precarga; varió
  0,95–3,10 s en pasadas exploratorias). `gpu` S4 crea un `<video>` para `canPlayType` y
  suma ~0,6 s de inicialización en esa página.
- **Regresión y conclusión:** `smoke_s2b.py` 47/47 ×2; `smoke_s2c.py` s2c-mp 22/22,
  shields 21/21 ×2, shields-mp 21/21, palette 8/8, s2c mono 22/22 en reintento (1 check
  transitorio en la primera pasada); 0 crashes/0 huérfanos. `smoke.py` S2a espera el título
  viejo y falla igual con el binario S3 (pre-existente). **S4 = primer slice logrado con
  salvedades; no promocionar** el shell a `master` como sustituto de CEF: YouTube 1080p
  bloqueado por MSE/API, WebGL/WebGPU no habilitados, VA-API desactivado por
  `servo-media-gstreamer` 0.9.0, audio real/DRM pendientes. Próximos pasos: habilitar y
  probar `webgl`/`webgpu`, resolver `MediaSource`/MSE para YouTube, audio real en escritorio,
  decidir VA-API y seguir S2d.

## Servo 0.9.0 — S4b y S2d WebGL/WebGPU, audio aislado e historial propio (Linux/Xvfb, 2026-12-22, experimental)

Rama `experiments/servo-shell` (sin merge ni push): `s2/Cargo.toml` pasa a
`servo = { version = "=0.9.0", features = ["media-gstreamer", "webgl", "webgpu"] }` y
`Preferences` activa `dom_webgl2_enabled`/`dom_webgpu_enabled`; `Cargo.lock` suma **31
crates únicos nuevos** (`mozangle` 0.7.1, `servo-webgl`/`servo-webgpu` 0.9.0,
`servo-webgpu-traits`, `servo-script-webgpu`, `wgpu-core{,-deps-apple,-deps-emscripten,-deps-windows-linux-android}`
30.0.2, `wgpu-hal`, `wgpu-types`, `wgpu-naga-bridge`, `naga`, `naga-types`, `ash`,
`spirv`, `gpu-allocator`, `khronos-egl`, `glutin_wgl_sys`, `range-alloc`,
`raw-window-metal`, `ordered-float`, `codespan-reporting`, `document-features`, `litrs`,
`macro_rules_attribute{,-proc_macro}`, `presser`, `unicode-width`, `bit-set`,
`bit-vec`). Build release `--locked` clang 18 (`env -i`, `CC=clang`, `CXX=clang++`,
`PKG_CONFIG=/usr/bin/pkg-config`, jobs=2): **24:59,84** de dependencias (RSS máx
4 265,5 MiB, 0 warnings; fallo solo de la raíz por un error de tipos propio) + **16,16 s**
de recompilación de raíz = **~25:16** total, **0 warnings/0 errores**; binario
**182 764 088 B (174,30 MiB)**, sha256 `f2fd3bc3…74dd2`, **+18,60 MiB (+11,95 %)** frente a
S4a (163 257 648 B / 155,69 MiB); `s2/target` **6,93 GiB** (+1,85 GiB, +36,47 %). Detalle,
comandos, APIs y limitaciones en
[`experiments/servo-shell/s4b/REPORT.md`](../experiments/servo-shell/s4b/REPORT.md) y
[`s4b/results/build.json`](../experiments/servo-shell/s4b/results/build.json).

**WebGL/WebGL2/WebGPU (Xvfb aislado :83, `JUPITER_S4B_TEST=1`, llvmpipe,
`LIBGL_ALWAYS_SOFTWARE=1`, 9 escenarios S4b + 6 baseline S4a, 0 crashes/0 huérfanos):**

| Sonda | S4a (baseline) | S4b |
|---|---|---|
| `getContext('webgl')` | `null` | contexto real, `VENDOR/RENDERER=Mozilla/Servo`, `UNMASKED_RENDERER_WEBGL=llvmpipe (LLVM 20.1.2, 256 bits)`, Mesa, 16 ext. |
| WebGL1 clear + triángulo + `readPixels` | no aplica | clear `[26,128,230,255]`; centro `[255,0,0,255]`; esquina `[26,128,230,255]`; `glError=0` |
| `getContext('webgl2')` | `null` | contexto real WebGL 2.0/GLSL ES 3.00, 4 ext.; clear/triángulo OK (`glError=0`) |
| WebGPU | `navigator.gpu` `undefined`, `getContext('webgpu')` `null` | `navigator.gpu` objeto, `getContext('webgpu')` real, `requestAdapter()` → `Intel(R) HD Graphics 520 (SKL GT2)` (vendor 32902/device 6422), `requestDevice()` `{ok:true}` |

Captura `s4b/screenshots/gpu.png` (canvas dibujados; píxel rojo `(96,68)=(255,0,0)`).
WebGL en Xvfb es software (llvmpipe); WebGPU se probó a nivel de contexto/adaptador/
dispositivo, sin benchmark ni 1080p. **MSE/YouTube:** no existe `MediaSource`,
`ManagedMediaSource` ni `MediaCapabilities` en Servo 0.9.0 (WebIDL con
`/*or MediaSource */` comentado, TODO en `htmlmediaelement.rs:1869`, sin feature/pref);
YouTube `watch?v=YE7VzlLtp-4` carga en 5,252 s pero `<video>` sigue `readyState=0`,
`networkState=0`, `error=null`, `src=""`, `currentTime=0`, `duration=null`, 0×0,
`play()` pendiente tras 2 clics reales y 2 intentos, texto «No puedes reproducir este video
en tu navegador», 18 mensajes consola y 5 bloqueos Escudos. En cambio, el H.264
progresivo remoto (`interactive-examples.mdn.mozilla.net/.../flower.mp4`, 960×540,
5,055 s) y el playback local VP9+Opus/H.264+AAC reproducen reales (`readyState=4`,
`currentTime` avanzando, 9/9 checks), confirmando que el bloqueo de YouTube es MSE/API.

**Audio aislado:** `pulseaudio` no está instalado; hay PipeWire 1.0.5 + pipewire-pulse +
WirePlumber 0.4.17 + `pactl`/`aplay` y `pulsesink`/`pipewiresink`/`alsasink`/`fakesink`.
El runner arranca dbus-daemon + PipeWire + pipewire-pulse + WirePlumber propios en
`XDG_RUNTIME_DIR` temporal con sink nulo `s4b-null-sink` (sin tocar el audio del
escritorio). En `local-vp9-unmuted-audio` (clic real, `muted=false`, 12/12 checks) hay un
`sink-input` activo de `servo-s2-shell` (`media.name=Audio`, `Destino: 16=s4b-null-sink`,
`Pausado: no`, volumen 100 %, sink `RUNNING`): **GStreamer conecta y envía audio al sink
nulo aislado**; no se verificó sonido audible en altavoces reales. Sin servidor Pulse el
error de `pulsesink` es `Failed to connect: Conexión rechazada`; ALSA `type null` se
probó y dejó colgado el playback (descartado).

**S2d — historial propio por pestaña:** pila `Vec<String>` + índice en `Tab`, actualizada
en `notify_url_changed` (SPA/hash) y `Complete` (sin duplicar redirecciones), atrás/
adelante con `WebView::load(url)` (fallback nativo si la pila está vacía), conservada al
dormir (`tab_wake ... history_restore=own_stack`) y persistida en `<data_dir>/session-history.txt`
para `--restore-session`; sincroniza el índice con `notify_history_changed` solo si coincide
exactamente. Pruebas Xvfb: `history-s2d` **14/14** (A→B→C, atrás/adelante antes y después
de dormir/despertar con `--sleep-after-secs 2`, Ctrl+Q, `--restore-session` restaura pila
e índice) y `history-redirect` **2/2** (302 sin duplicar). Limitaciones: esquemas
`jupiter://`/`data:` no entran en el sidecar de sesión (igual que `session.txt`) y una
carga abortada no se registra.

**Recursos y coste (mismo runner/Xvfb; MiB; una pasada; CPU = % de 1 núcleo):**

| Escenario | S4a PSS / hilos / CPU | S4b PSS / hilos / CPU | Delta PSS |
|---|---|---|---:|
| `control` (`jupiter://newtab`) | 257,41 / 48 / 0,33 % | **275,54 / 49 / 9,95 %** | **+18,13 (+7,04 %)** |
| `gpu` | 221,88 / 48 / 3,32 % | **282,89 / 53 / 2,98 %** | **+61,01 (+27,50 %)** |
| `local-vp9-opus` | 271,37 / 62 / 98,30 % | **277,99 / 63 / 98,45 %** | +6,62 (+2,44 %) |
| `local-vp9-unmuted-audio` | 265,27 / 61 / 92,30 % | **273,64 / 62 / 94,32 %** | +8,37 (+3,16 %) |
| `remote-progressive` (H.264 MDN) | 340,92 / 66 / 163,72 % | **349,66 / 67 / 162,91 %** | +8,74 (+2,56 %) |
| `youtube` (carga 3 s) | 602,60 / 77 / 18,53 % | **649,86 / 81 / 14,55 %** | +47,26 (+7,84 %) |
| `youtube` (tras clics 3 s) | 606,57 / 75 / 1,32 % | **664,12 / 79 / 1,32 %** | +57,55 (+9,49 %) |

`window_ready` no empeoró (0,177 s S4b vs 0,181 s S4a en `control`); los tiempos a
`Complete` de medios/remoto variaron entre 0,91 y 2,86 s (init GStreamer/red). El
sobrecoste viene de `webgl`/`webgpu` (mozangle, hilos WebGL/WGPU, contexto llvmpipe y
global wgpu/Vulkan) y del historial propio. Regresión: `smoke_s2b.py` 47/47,
`smoke_s2c.py` s2c-mp 22/22, shields 21/21, palette 8/8 y s2c mono 22/22 en tercer
intento (check transitorio pre-existente «3 pestañas despiertas al inicio»; se midió la
misma carrera F10 ~1,98 s vs `tab_sleep` ~2,13 s con S4a y S4b); 0 crashes/0 huérfanos.
**Conclusión S4b/S2d:** slice logrado y medido; **no promocionar** a `master` como
sustituto de CEF: MSE/YouTube bloqueado estructuralmente en Servo 0.9.0, WebGL software
en Xvfb, WebGPU sin benchmark/1080p, audio solo contra sink nulo aislado, VA-API eliminado
por `servo-media-gstreamer` 0.9.0 y DRM fuera de alcance. Próximos pasos: decidir
implementación/parche de MSE, audio real en escritorio, WebGPU con dibujo/benchmark y GPU
real, y completar S2d (chrome/popups/descargas).

## Servo — build limpio y SpiderMonkey desde fuente (Linux, 2026-12-20, experimental)

Rama `experiments/servo-shell` (`clean-build/`, commits `ff4152f` y `7b82022`, sin merge).
Con `clang` 18/libclang-dev/-dev instalados se validó el build limpio real de S0 en target
vacío, bajo `env -i`, sin shim de fontconfig ni `CPATH` de libz-sys; único ajuste
`PKG_CONFIG=/usr/bin/pkg-config`. Detalle y comandos en
[`experiments/servo-shell/clean-build/REPORT.md`](../experiments/servo-shell/clean-build/REPORT.md).

| Build limpio S0 | Tiempo pared | Target | Binario | Smoke |
|---|---:|---:|---:|---|
| Normal (`mozjs_sys` precompilado), clang 18.1.3 | **25:13,36** | 2,93 GiB | 159 773 272 B (152,37 MiB) | local OK (1 proc/47 hilos, 230,65 MiB PSS, 218,27 privada) |
| `MOZJS_FROM_SOURCE=1`, clang 19.1.1 | **46:42,07** | 4,24 GiB | 158 760 032 B (151,41 MiB) | 3/3 OK (local 238,13 MiB PSS/219,10 privada/48 hilos; http 239,71/219,43/47 hilos; selftest OK) |

- Clang 18 falla con `MOZJS_FROM_SOURCE=1`: SpiderMonkey 153 exige clang/llvm ≥19
  (`ERROR: Only clang/llvm 19.0 or newer is supported (found version 18.1.3)`); con
  `clang-19`/`clang++-19`/`libclang-19-dev`/`llvm-19-dev` compila SpiderMonkey real
  (`libjs_static.a` ~488 MiB) sin errores y sin tarball precompilado. Smoke 3/3 (local/http/
  selftest) en Xvfb aislado, código 0, 0 huérfanos.
- Recomendación: build normal (~25 min) para iterar en S2; `MOZJS_FROM_SOURCE=1` (~47 min)
  solo para CI/validación de toolchain. Los workarounds históricos de fontconfig/libz-sys ya
  no son necesarios; `clean-build/scripts/build-clean.sh` acepta `CLEAN_CC`, `CLEAN_CXX`,
  `CLEAN_LIBCLANG_PATH`, `CLEAN_PKG_CONFIG` y `CLEAN_MOZJS_FROM_SOURCE`.

## Servo 0.9.0 — S2a núcleo compartido y `jupiter://` (Linux/Xvfb, 2026-12-20, experimental)

Rama `experiments/servo-shell` (`s2/`, commit `0aab5f1`, sin merge): crate `servo-s2-shell`
depende de `jupiter-core` (`config`/sesión compartidos, sin CEF), sirve `jupiter://newtab` y
`jupiter://settings` con `ProtocolHandler`/`ProtocolRegistry` (acento/fondo/buscador
persistidos con `config::save`), y guarda/restaura `session.txt` con `--restore-session`.
Build limpio normal con clang 18: **24:39,32**, target 3,15 GiB, binario **152,51 MiB**, 0
warnings. Detalle/API/limitaciones en
[`experiments/servo-shell/s2/REPORT.md`](../experiments/servo-shell/s2/REPORT.md).

| Escenario S2a (`jupiter://newtab`, Xvfb) | Procs | Hilos | PSS | Privada | CPU | Arranque window_ready/load |
|---|---:|---:|---:|---:|---:|---:|
| Monoproceso | 1 | 47 | 241,02 MiB | 227,59 MiB | 0,0 % | 0,165 s / 0,171 s |
| Monoproceso (repetición) | 1 | 47 | 239,27 MiB | 225,79 MiB | 0,0 % | 0,169 s / 0,198 s |
| `--multiprocess` | 2 | 54 | 244,99 MiB | 215,18 MiB | 0,0 % | 0,168 s / 0,202 s |
| `--multiprocess` (repetición) | 2 | 54 | 243,59 MiB | 214,00 MiB | 0,0 % | 0,164 s / 0,192 s |

- Smoke real con `xdotool` en Xvfb aislado: **27/27 checks** en mono y multiproceso, 0
  huérfanos. Verifica `jupiter://newtab`, Ctrl+L → `jupiter://settings`, cambios reales de
  acento/fondo/buscador, `config.txt` persistido y recarga, 3 pestañas, `session.txt` al
  salir y restauración con `--restore-session`; `cargo test -p jupiter-core` 11 OK.
- Hallazgo: el submit GET nativo a `jupiter://` no disparaba el handler en Servo 0.9.0; se
  resolvió con listener `submit` + `location.href` a la URL GET. **No comparable 1:1 con
  CEF** (sin medios/GPU real, shell mínimo). S2b pendiente: `page_theme` compartido,
  historial, marcadores, Escudos, paleta/juegos, `page_state`, chrome persistente/popups.

## Servo 0.9.0 — S5 evaluación y puerta de promoción (2026-12-22, experimental)

Informe completo en
[`experiments/servo-shell/s5/REPORT.md`](../experiments/servo-shell/s5/REPORT.md).
**Veredicto: se queda en laboratorio; no se promociona a `master`** (ni como default ni
“modo ligero” público). A favor: `jupiter-core` reutilizado en 11 páginas `jupiter://`,
ahorro de RAM/procesos en shell mínimo (S2b 1 proc/257,02 MiB PSS vs CEF 6/448,8 MiB;
S2c Memory Saver mp 270,32→248,20 MiB), WebGL1/2 y WebGPU adapter/device reales, playback
local GStreamer y H.264 progresivo remoto, Escudos con bloqueo de red real, historial
propio persistente. Bloqueos: **MSE/`MediaSource`/`MediaCapabilities` ausentes en Servo
0.9.0 → YouTube no reproduce** (no es códec/red); faltan `IntersectionObserver`,
`indexedDB`, `ResizeObserver`, `fetchStart`; VA-API eliminado por
`servo-media-gstreamer`; WebGPU sin benchmark, WebGL software; audio solo contra sink
nulo; sin API de descargas; sin chrome/popups persistentes; DRM fuera de alcance; +18,6 MiB
binario y +18–61 MiB PSS tras WebGL/WebGPU. La puerta (≥30 % menos recursos con paridad
funcional, CPU/1080p no peor, matriz de webs OK) **no se cumple**. Congelar como
referencia, revisar releases mensuales de Servo (reabrir si llegan MSE/APIs/medios) y
mantener CEF + `jupiter-core` como navegador estable.

## ¿Decodifica por hardware?

**No en este equipo, y no es sólo un flag:**

- El código antiguo activaba `VaapiVideoDecodeLinuxGL`, nombre que **ya no existe** en Chromium/CEF 158.
  Se corrigió a `AcceleratedVideoDecodeLinuxGL` (feature vigente desde Chromium 131) + se
  mantienen `VaapiIgnoreDriverChecks` e `--ignore-gpu-blocklist`.
- Con el flag correcto y también probando `--use-gl=angle --use-angle=gl
  --disable-gpu-driver-bug-workarounds`, `mediaCapabilities.decodingInfo` sigue dando
  `powerEfficient=false` para VP9/AV1 y la traza de `libva` (`LIBVA_TRACE`) sólo registra
  inicialización y consultas de capacidades: **ningún `vaBeginPicture`**.
- `vainfo` (iHD e i965) en este Skylake **no expone perfiles VP9 ni AV1** (sí H264/VP8/HEVC/MPEG2/VC1).
- El build oficial de CEF no incluye H264/AAC (`MediaSource.isTypeSupported` → `h264=false`), y
  YouTube sirve AV1/VP9. Por eso todo el vídeo de YouTube va por software aquí.

**Windows / Victus:** medido el 2026-12-18 (ver sección siguiente): `mediaCapabilities` da
`powerEfficient=true` para **AV1 4K** y YouTube 4K60 AV1 reproduce con ~0,25 de un núcleo (frente
a ~2,76 en el ThinkPad Linux por software). VP9 4K sale `supported/smooth` pero
`powerEfficient=false`; H.264 sigue sin soporte en el build oficial de CEF.

## Firefox 161 en el mismo equipo

Mismo vídeo, 4K60, reproduciendo:

- 12 procesos, **PSS ~1159 MiB** (osciló entre ~1075 y ~1590 MiB), RSS sumado 1917 MiB.
- CPU total **~247 % de un núcleo** (≈2,5 de 4 núcleos): `RDD Process` (decodificación) 204 %,
  `Isolated Web Content` 22 %, `firefox-bin` 19 %. También decodifica por **software**.
- Visualmente casi todos los frames se perdían (se veía como imágenes estáticas), peor que Jupiter.

Conclusión de esta máquina: **cambiar de motor no arregla la decodificación por hardware**; Firefox
tampoco usa VA-API aquí y en 4K rindió peor. Para 4K60 hace falta una GPU/driver con VP9/AV1
VA-API (o DXVA en Windows). A 1080p Jupiter es usable; en reposo el coste es ~420 MiB PSS con 8
procesos. Gecko tampoco es embebible en un shell Rust, así que el plan es mantener CEF y verificar
Windows con `gabriel-windows`.

## Windows — Victus (2026-12-18)

Equipo: HP Victus 15-fb2xxx (AMD Ryzen 5 7535HS, 6 núcleos / 12 hilos, 16 GB RAM, AMD Radeon
RX 6550M + Radeon Graphics, Windows 11 Pro). Build: **release**, CEF 158.1.1, ventana real.
Medición con `scripts\bench.ps1`: RAM = working set sumado (WS) y memoria privada; CPU = delta de
tiempo de CPU de todos los procesos en la ventana, en % de los 12 hilos lógicos y su equivalente
en núcleos.

| Escenario | Procesos | WS | Privada | CPU (% total) | De un núcleo | Notas |
|---|---:|---:|---:|---:|---:|---|
| Reposo, 1 pestaña nueva (15 s) | 5 | 293 MiB | 184 MiB | 0,16 % | 0,02 | browser + gpu + renderer + 2 utility |
| 3 pestañas despiertas (15 s) | 7 | 419 MiB | 248 MiB | 0,04 % | 0,01 | `example.com` + `example.org` de fondo |
| 3 pestañas, **2 dormidas** (15 s) | **5** | **306 MiB** | 189 MiB | 0,15 % | 0,02 | `sleep_after_secs=5`; páginas gzip de 67 y 66 B |
| YouTube 4K60 AV1 forzado (20 s) | 7 | 1295 MiB | 1148 MiB | 1,89 % | 0,23 | 3840×2160@60, `av01.0.13M.08 / opus (251)`; +2 frames perdidos en ~25 s |
| YouTube 4K60 AV1 (2ª ventana, 15 s) | 7 | 1289 MiB | 1137 MiB | 2,09 % | 0,25 | GPU 1,58 s + renderer 2,05 s + browser 0,17 s + utility 0,06 s |

Vídeo usado: Big Buck Bunny 60fps 4K (`https://www.youtube.com/watch?v=aqz-KE-bpKQ`), calidad
`2160p60` forzada por CDP (`setPlaybackQualityRange('hd2160','hd2160')`) y reproducción iniciada
con gesto por CDP.

**Decodificación por hardware en Windows:** `navigator.mediaCapabilities.decodingInfo()` para
4K60 da AV1 (`av01.0.13M.08`) **`supported=true, smooth=true, powerEfficient=true`**; VP9
(`vp09.00.51.08`) `supported=true, smooth=true, powerEfficient=false`; H.264 (`avc1.640028`)
`supported=false`. Con el vídeo real 4K60 AV1 el consumo es **0,23–0,25 de un núcleo**, muy por
debajo de los ~2,76 del ThinkPad Linux por software y de Firefox (~2,47). Se mantiene el workaround
`--disable-direct-composition` de `app.rs`.

**Validación Memory Saver v2 en vivo (misma máquina):**
- Audio-aware: `flower.webm` en bucle con `sleep_after_secs=5` y `min_free_mb=0`; a los 9 s la
  pestaña seguía despierta con `♪` en la barra y target CDP vivo, mientras `example.org` se durmió
  en 66 B gzip.
- LRU: `min_free_mb=999999` y `sleep_after_secs=0` con 3 pestañas de fondo; cayeron una por tick
  de 5 s: `tab-2` a los 10 s, `tab-3` a los 15 s y `tab-4` a los 20 s (empate de inactividad
  resuelto por id). Configuración original restaurada al terminar.

Pendiente en Windows: comparativa formal contra Firefox/Chromium/Electron en esta misma máquina.

## Spike egui + CEF OSR (Windows/Victus, 2026-12-18, descartado)

Rama `experiments/egui-shell` (no mergeada): `eframe/egui 0.38.1` (glow) + `modern-egui 0.3.0` +
`egui-phosphor 0.15` + CEF 158 windowless (OSR software con `RenderHandler::on_paint` → textura
egui, `multi_threaded_message_loop=1`). Ventana 1200×780 DIP a 125 % de escala. Medición con
`scripts\bench.ps1 -Name egui-shell`:

| Escenario | Procesos | WS | Privada | CPU (% total) | De un núcleo | Notas |
|---|---:|---:|---:|---:|---:|---|
| Reposo, página interna simple (15 s) | 5 | 334 MiB | 228 MiB | 0,03 % | ~0,00 | UI event-driven; duerme sin frames |
| YouTube 4K60 AV1 forzado por CDP (20 s) | 8 | 1331 MiB | 1151 MiB | 6,96 % | **0,84** | 0 frames perdidos; `powerEfficient=true` AV1 |

Comparado con CEF Views: reposo 293 MiB WS / 184 privada → **+41 MiB WS y +44 privada**;
YouTube 4K 7 procs / 1295 MiB / 0,23–0,25 núcleo → **+1 proceso, +36 MiB y ~3,4× CPU**. El coste
extra está en el proceso browser (13,33 s de 16,7 s de CPU en la ventana): copia BGRA→RGBA en
`on_paint`, subida de textura egui y composición/swap. La GPU sigue decodificando AV1 por hardware
y el vídeo no pierde frames, pero el peaje de OSR software es alto.

**Decisión:** no migrar a OSR software; mantener CEF Views y pulir páginas internas + barra
nativa. Detalle en `experiments/egui-shell/README.md` (rama `experiments/egui-shell`).

## Rediseño visual en CEF Views (Windows/Victus, 2026-12-18)

Rama `feat/rediseno-cef-views`. Medido con `scripts\bench.ps1` en reposo (1 pestaña nueva, 15 s):

| Versión | Procesos | WS | Privada | CPU (% total) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| Antes (Fase 6) | 5 | 293 MiB | 184 MiB | 0,16 % | 0,02 |
| Después (rediseño CEF Views) | 5 | 304 MiB | 200 MiB | 0,11 % | 0,01 |

Mismos 5 procesos y CPU igual o menor; +11 MiB WS por la página interna (tarjetas, gradientes y
tipografía). Lo demás es CSS/HTML en las páginas bajo demanda y colores/hover/DWM en la barra
nativa. Capturas antes/después en `docs/capturas/` (`antes-cef-views.png`,
`despues-nueva-pestana.png`, `despues-historial.png`, `despues-marcadores.png`,
`despues-ajustes.png`).

## Escudos por sitio — Fase 7a (Windows/Victus, 2026-12-18)

Rama `feat/fase7-escudos-por-sitio`. Medido con `scripts\bench.ps1` en reposo (1 pestaña nueva,
15 s): **5 procesos / 290 MiB WS / 189 MiB privada / 0,01 núcleo**. Sin procesos extra ni
regresión apreciable frente a la medición anterior (304 MiB).

Validación en vivo con una página local que carga `ad.doubleclick.net/ad.png` y
`pagead2.googlesyndication.com/pagead/js/adsbygoogle.js`: Escudos los cancela y contabiliza
(2 bloqueados, `Scripts` 1 + `Imágenes` 1) en la tarjeta del sitio y en el global; el botón de la
barra pasa a `Escudos · 2`. Al pulsar «Desactivar en este sitio» se añade `127.0.0.1` a
`shields_allowlist` en `config.txt`, la página muestra «En allowlist» y al recargar el sitio ya
no bloquea. «Activar en este sitio» lo revierte. Captura: `docs/capturas/despues-escudos.png`.

## Escudos: cosméticos, scriptlets y avisos de cookies — Fase 7b (Windows/Victus, 2026-12-18)

Rama `feat/fase7-escudos-cookies-cosmeticos`. Medición en reposo (1 pestaña nueva, 15 s):
**5 procesos / 290 MiB WS / 185 MiB privada / 0,03 núcleo** (sin procesos extra ni regresión
frente a 7a).

Validación en vivo con página local (`http://127.0.0.2:8765/`):
- `#cookie-banner` queda `display:none` por CSS y el scriptlet de limpieza se ejecuta
  (`window.__jupiterCookieCleanup > 0`).
- `#AC_ad` (regla genérica `###AC_ad` de la lista) queda oculto tras el escaneo de clases/ids
  (`window.__jupCosmeticScan = 1`, `<style id="jup-shields-generic">` con `#AC_ad{...}`).
- Toggle «Avisos de cookies» desde la página de Escudos: al desactivarlo y recargar,
  `#cookie-banner` vuelve a `display:block` y `cleanup=0` (los cosméticos siguen activos); al
  reactivarlo vuelve a ocultarse. Configuración y datos de usuario restaurados.
- Captura: `docs/capturas/despues-escudos-filtros.png`.

## Arranque con pestañas de fondo dormidas + favicons (Windows/Victus, 2026-12-18)

Rama `feat/arranque-dormidas-favicons`. Escenario: sesión guardada con 4 pestañas
(`127.0.0.1:8765/a` activa + `localhost:8765/b`, `127.0.0.2:8765/c`, `127.0.0.1:8765/d`),
misma máquina y ventana (1480×980), 15 s tras 7 s de arranque:

| Escenario | Procesos | WS | Privada | CPU | Renderers |
|---|---|---|---|---|---|
| Antes: 4 pestañas restauradas despiertas | 8 | 477 MiB | 249 MiB | 0,27 s / 15 s (0,02 núcleo) | 4 |
| **Después: activa despierta + 3 de fondo dormidas** | **5** | **278 MiB** | **149 MiB** | 0,44 s / 15 s (0,03 núcleo) | **1** |

−199 MiB de working set (−42 %), −100 MiB privada y 3 renderers menos; el pequeño consumo de
CPU extra es el arranque inicial dentro de la ventana medida.

Validación en vivo (servidor local con favicons PNG por ruta y un ICO de respaldo en
`/favicon.ico`):
- Al arrancar solo hay 1 target CDP/renderer (`/json`); las pestañas de fondo muestran `◌` y su
  dominio (`localhost`, `127.0.0.2`, `127.0.0.1`) sin cargar la página.
- La pestaña activa pinta su favicon (naranja "A"). Al hacer clic en cada dormida se crea su
  renderer (`targets` 1→2→3→4), carga la página y aparece su favicon: verde "B" y azul "C" vía
  `<link rel="icon">`; amarilla "D" vía `/favicon.ico` (ICO PNG embebido) como respaldo.
- Peticiones observadas en el servidor: `/favicon.ico` y `/icon/<x>.png` (dos por página cuando
  CEF reporta primero el icono por defecto y luego el del `<link>`), sin consultar servicios de
  terceros. Caché en memoria por URL.
- Datos y configuración de usuario restaurados; 0 procesos al cerrar.
- Capturas: `docs/capturas/despues-arranque-dormido.png` (arranque: activa con favicon y 3
  dormidas) y `docs/capturas/despues-favicons.png` (4 pestañas despiertas con favicon).

## Paleta de comandos Ctrl+K — Fase 8a, entrega 1 (Windows/Victus, 2026-12-18)

Rama `feat/fase8a-paleta-ctrl-k`. Reposo (1 pestaña nueva, 15 s): **5 procesos / 320 MiB WS /
217 MiB privada / 0,28 s CPU = 0,16 % total (0,02 de un núcleo)**; GPU 97 MiB (variación habitual
entre mediciones de 293–322 MiB; sin procesos extra).

Validación en vivo (sesión de 2 pestañas: `127.0.0.1:8765/a` activa + `localhost:8765/b` dormida;
marcadores e historial de prueba; teclado real con `keybd_event` y CDP):
- `Ctrl+K` abre la pestaña `Paleta` (1 renderer extra): secciones Pestañas abiertas (2, con
  «Anterior» en la de origen y «◌ Dormida» en la de fondo), Acciones (7), Marcadores (3) e
  Historial reciente (3) = 15 resultados. `Ctrl+K` otra vez dentro no duplica la pestaña.
- Filtro «ajustes» (sin acentos, instantáneo): quedan «Ajustes» + «Buscar «ajustes» en Google»;
  Enter real navega la pestaña-paleta a Ajustes (`https://jupiter.invalid/palette?action=settings`
  interceptado en `on_before_browse` y despachado al hilo UI). Título «Ajustes - Jupiter Rust».
- Desde Ajustes: `Ctrl+K` → paleta; `Esc` → cierra la pestaña-paleta y vuelve a Ajustes.
- Filtro `127.0.0.1:8765/b`: fila dinámica «Abrir 127.0.0.1:8765/b»; Enter navega a
  `http://127.0.0.1:8765/b` (`action=go` + `state::normalize_input`), título «Página B».
- Elegir la pestaña dormida «localhost» desde la paleta cierra la paleta, despierta esa pestaña
  y activa `http://localhost:8765/b` (el resto de pestañas sigue intacto).
- Datos y configuración de usuario restaurados; 0 procesos al cerrar.
- Capturas: `docs/capturas/despues-paleta-ctrl-k.png` (paleta vacía) y
  `docs/capturas/despues-paleta-filtro.png` (filtro «ajustes» con selección de teclado).

## Inicio con widgets, acento y fondos — Fase 8a, entrega 2 (Linux/Xvfb, 2026-12-19)

Rama `feat/fase8a-widgets-temas-gabriel-linux` (base `master` = `1643179`). Medición con
**Xvfb aislado** (1280×900, sin escritorio real), `HOME`/`XDG_DATA_HOME` temporales, binarios
**release** y el mismo método que la sección Linux: PSS/RSS de `/proc/<pid>/smaps_rollup` y delta
de ticks de `/proc/<pid>/stat` en ventana de 10 s. Al ser compositing por software, el CPU
absoluto no es comparable con la tabla de display real; sirve para comparar antes/después en
igualdad de condiciones. Ambos binarios se midieron con ventana de 16 s y otra a los 34 s: en las
dos versiones aparece un 7.º proceso transitorio (service worker/arranque) que desaparece solo;
el estado estable son **6 procesos**.

| Versión (reposo, nueva pestaña, 34 s) | Procesos | PSS | Privada | CPU (1 núcleo) | Renderer |
|---|---:|---:|---:|---:|---:|
| `master` `1643179` (antes) | 6 | 434,5 MiB | 313,9 MiB | 3,70 % | 3,20 % |
| Widgets + acento/fondos (después) | 6 | 457,2 MiB | 333,3 MiB | 3,00 % | 2,50 % |

- Δ después: **+22,7 MiB PSS / +19,4 MiB privada**, mismo número de procesos (el DOM/CSS de los
  widgets vive en el renderer existente; ~+8 MiB renderer, +4 navegador, +9 red variable).
  CPU sin subida medible (3,0 % vs 3,7 %, dentro de la variación de Xvfb). A los 16 s: 7 procs /
  465,1 MiB PSS / 3,00 % en la nueva frente a 7 procs / 442,7 MiB PSS / 3,10 % del baseline.
- **Reloj y CPU**: el primer prototipo actualizaba segundos cada segundo y gastaba **6,3 %** de un
  núcleo en Xvfb (renderer 5,6 %; `contain`/`will-change` solo bajaba a 5,5 %) por repintar la
  página cada segundo. Se cambió a minutos alineados al minuto (coste ~0 en reposo) con segundos
  opcionales al hacer clic: 3,0 % y 6,3 % medidos con el mismo perfil.
- Validación en vivo por CDP (Xvfb aislado): reloj `15:05` → clic → `15:05:56` → `15:05:57` →
  clic → `15:05`; Pomodoro 25:00 → modo corto 05:00 → iniciar 04:59 → pausar/reanudar → reset;
  sonidos lluvia/ruido marrón/oleaje/viento alternan, volumen 55→80 % (label y ganancia) y
  detener los apaga (`AudioContext` creado y sin errores; en Xvfb queda `suspended` por no haber
  salida de audio); selector de fondo océano escribe `page_theme=ocean` en `config.txt`;
  Ajustes cambia acento azul (`--accent:#3f8cff`), fondo negro OLED
  (`--bg:#050608`, glows transparentes), atardecer (`--bg:#17100e`) y `mica=1`; «Restablecer»
  vuelve a `accent=violet`, `page_theme=aurora`, `mica=0` y la nueva pestaña lo refleja.
- **Validado después en Windows/Victus (2026-12-21)**: audio real con `AudioContext` en
  `running` y Mica/DWM medidos en la sección Windows al final; en Xvfb no hay dispositivo de
  salida (el grafo Web Audio se crea sin errores y queda `suspended`).
- Capturas: `docs/capturas/despues-inicio-widgets.png` (inicio con widgets),
  `docs/capturas/despues-inicio-acento.png` (fondo atardecer + acento azul) y
  `docs/capturas/despues-ajustes-apariencia.png` (tarjeta Apariencia de Ajustes).

## DevTools integrado y CDP opt-in (Linux/Xvfb, 2026-12-19)

Base `master` = `1643179`. Medición en Xvfb aislado (1280×860, `HOME` y `XDG_*` temporales,
release). Mismo método PSS/CPU que la sección Linux; el CPU de Xvfb no es comparable con display
real.

| Estado (reposo, nueva pestaña, ventana 10 s) | Procesos | PSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|
| DevTools cerrado (inicio) | 6 | 439,5 MiB | 314,1 MiB | 4,0 % |
| DevTools abierto | 7 | 625,4 MiB | 456,4 MiB | 1,4 % |
| DevTools cerrado tras usarlo | 6 | 504,1 MiB | 375,1 MiB | 3,2 % |

- DevTools es la ventana propia de CEF (`ShowDevTools`): mientras está abierta suma **1 proceso
  renderer** y ~186 MiB PSS en esta medición; al cerrarla vuelve a 6 procesos (el frontend deja
  caché y no se fuerza GC). El uso normal no lo abre, así que el coste en reposo no cambia.
- Verificación funcional con `xdotool` solo dentro de Xvfb: `F12` abre/cierra; `Ctrl+Mayús+I`
  abre/cierra (también con el foco en DevTools); `Ctrl+Mayús+J` abre y no anida; clic derecho →
  `End` + `Enter` (Inspeccionar elemento) abre DevTools con `&panel=elements`; la app sigue viva
  en todos los casos. Sin `JUPITER_CDP_PORT`, los puertos 9222 y 9342 están cerrados y DevTools
  integrado sigue funcionando.
- Bug de CEF documentado (README fallo #15): con `LifeSpanHandler` propio en una pestaña
  `CefBrowserView`, `ShowDevTools` crashea en `NotifyBrowserCreated` salvo que
  `on_before_dev_tools_popup` marque `use_default_window = true` y se pase un `CefClient` no nulo.
- Capturas: `docs/capturas/despues-devtools.png` (Elements/Styles sobre la nueva pestaña) y
  `docs/capturas/despues-menu-inspeccionar.png` (menú contextual con «Inspeccionar elemento»).

## Juegos offline: 2048 y Serpiente (Linux/Xvfb, 2026-12-19)

Base `master` = `1643179`. Medición en Xvfb aislado (1280×860, `HOME`/`XDG_*` temporales, release),
PSS/CPU con ventana de 10 s tras 22 s de reposo:

| Página abierta (1 pestaña) | Procesos | PSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|
| Nueva pestaña (con buscador autofocus) | 6 | 448,8 MiB | 323,1 MiB | 4,0 % |
| Juegos → 2048 idle | 6 | 459,5 MiB | 333,2 MiB | **0,6 %** |
| Juegos → Serpiente pausada | 6 | 480,3 MiB | 353,3 MiB | **0,5 %** |

- Mismos 6 procesos: los juegos viven en el renderer de la pestaña bajo demanda. La CPU baja
  respecto a la nueva pestaña porque 2048 es dirigido por eventos y Serpiente detiene su
  `setInterval` al pausar/cambiar de juego (en Xvfb el cursor parpadeante del buscador de la
  nueva pestaña pesa más que el juego en reposo). El PSS sube ~11 MiB con 2048 y ~31 MiB tras
  dibujar el canvas de Serpiente (varianza de allocator/Xvfb incluida; sin bucle de animación).
- En vivo: `Ctrl+K` → texto «juegos» → Enter abre la página; flechas reales en 2048 (puntos 28),
  200 movimientos lógicos sin errores (puntos 368, récord 3096), nuevo juego reinicia a 2 fichas;
  Serpiente inicia con botón/Espacio, gira con Down/Left, Espacio pausa («Reanudar»/«En pausa»),
  reanuda y al cambiar a 2048 queda pausada.
- Capturas: `docs/capturas/despues-juegos-2048.png` y `docs/capturas/despues-juegos-serpiente.png`.

## Memory Saver v3 (Linux/Xvfb, 2026-12-19)

Base `master` = `1643179`. Pruebas en Xvfb aislado (1280×860, `HOME`/`XDG_*` temporales, release,
servidor HTTP local para el formulario). 60 tests unitarios OK, build sin warnings.

Medición con 3 pestañas (form local + nueva pestaña + Ajustes activo), ventana de 10 s tras dormir:

| Estado | Procesos | PSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|
| 3 pestañas despiertas (ventana corta de 3 s) | 9 | 503,7 MiB | 338,9 MiB | — (incluye carga) |
| 2 dormidas (solo Ajustes despierto, 10 s) | 7 | 462,6 MiB | 316,3 MiB | 0,60 % |

- Δ al dormir 2 pestañas: **−2 procesos, −41,1 MiB PSS, −22,6 MiB privada** (páginas simples en
  Xvfb). El indicador nativo mostró `◌ 2 · ~22 MB`, estimación conservadora (muestrea PSS a
  0,5/1,2 s; el ΔPSS externo de la ventana fue 41,1 MiB).
- **Política `sleep_never`**: con `sleep_never=localhost` y `sleep_after_secs=2`, tras 10 s
  seguían 2 páginas CDP vivas y no se creó `paging.bin`.
- **Ajustes**: chip `localhost ×` y formulario «Añadir sitio»; añadir `example.com` y quitar
  `localhost` guardó `sleep_never=example.com` en `config.txt` y al siguiente tick durmieron
  formulario y nueva pestaña (`pages=1`, `paging.bin` de **277 B gzip**, sin carpeta `paging/`).
- **Snapshot**: el registro del formulario en `paging.bin` incluyó `#snapshot:{"scrollY":900,...}`
  con nombre `Ada Lovelace`, notas `hola mundo` y select; **no** incluyó la contraseña (`secreto`)
  ni el input `hidden` (`no-debe-guardarse`). Al despertar con Ctrl+Tab se restauraron nombre,
  notas, select (`verde`/`azul`), checkbox, radio y scroll (`900`/`750`); la contraseña quedó vacía.
- **Archivo único**: `paging.bin` gzip con cabecera `JPG1` y registros `[id u32][len u32][texto]`;
  se mantiene lectura de `paging/tab-<id>.page` antiguo (gzip o texto plano).
- Captura: `docs/capturas/despues-memory-saver-v3.png` (Ajustes con chip y botón `◌ 2 · ~22 MB`).
- **Pendiente Windows/MSVC**: validar compilación, estimación de RAM por variación de disponible
  y indicador/atajos en Victus.

## Descargas nativas (Linux/Xvfb, 2026-12-19)

Base `master` = `3439cfb` + rama `feat/descargas-gabriel-linux`. Xvfb aislado (1280×860,
`HOME`/`XDG_*` temporales, release, servidor HTTP local en `127.0.0.1:8799`). 73 tests unitarios
OK, build sin warnings.

Medición en dos estados de la misma sesión (1 pestaña, ventana de 10 s en reposo):

| Estado | Procesos | PSS | Privada | CPU (1 núcleo) |
|---|---:|---:|---:|---:|
| Nueva pestaña (antes de navegar) | 7 | 465,8 MiB | 319,0 MiB | 3,40 % |
| Descargas tras 3 archivos (1 pestaña) | 7 | 466,2 MiB | 306,1 MiB | 0,90 % |

- **Sin procesos extra**: la página `Descargas` reemplaza a la página de prueba en el mismo
  renderer (7 procesos antes y después). ΔPSS +0,4 MiB, privada −12,9 MiB; el CPU baja porque la
  nueva pestaña tiene el cursor parpadeando en el buscador y `Descargas` es estática.
- **En vivo** (CDP con `userGesture=true` para clics de enlace, `xdotool` para botón/tooltip/teclado):
  - `/file` y `/second` responden `Content-Disposition: attachment; filename="informe final.txt"`
    → se guardan solos como `informe final.txt` (16 B) e `informe final (1).txt` (18 B), con su
    contenido correcto y sin diálogo «Guardar como».
  - `/evil` con `filename="../../evil.txt"` → CEF/Chromium entrega `_.._evil.txt`; queda dentro
    de `Downloads` y no se crea nada en `../evil.txt`. `sanitize_filename` cubre además rutas
    (`../../etc/passwd` → `passwd`), controles, caracteres inválidos y nombres reservados de
    Windows (`CON.txt` → `_CON.txt`).
  - Botón nativo `↓ 3` en la barra; tooltip con «3 en esta sesión · 0 en curso», última descarga
    y carpeta; clic con `xdotool` abre la pestaña `Descargas`. `Ctrl+K` → «descargas» muestra la
    acción y al pulsarla navega a la página; la página lista nombre, estado `COMPLETADA`, URL,
    ruta y tamaño (y el estado vacío si no hay descargas).
- **CEF 158**: `DownloadHandler::can_download` del wrapper Rust devuelve `false` por defecto
  (fallo #18); sin sobrescribirlo a `1` la descarga se cancela antes de `on_before_download`.
  La segunda descarga del mismo sitio dispara el permiso `MULTIPLE_DOWNLOADS`; sin
  `PermissionHandler` CEF lo ignora (fallo #19) y `TabPermissionHandler` lo acepta.
- Captura: `docs/capturas/despues-descargas.png` (barra con `↓ 3` y página `Descargas`).
- **Pendiente Windows/MSVC**: compilar y validar `%USERPROFILE%\Downloads`, nombres inválidos
  reservados, permisos de descargas múltiples y el indicador al redimensionar la ventana.

## Flags CEF experimentales — carril 4 (Linux/Xvfb, 2026-12-19, rama experimental)

Rama `experiments/cef-flags-gabriel-linux` (base `master` `4bdd448`, **sin merge ni
promoción**). Benchmark reproducible en
[`experiments/cef-flags/`](../experiments/cef-flags/REPORT.md) (fixture HTTP local con 3
orígenes `127.0.0.1` / `localhost` / `127.0.0.2` y 6 iframes cross-site, 3 pestañas abiertas
con `xdotool` Ctrl+L/Ctrl+T, Xvfb aislado 1440×940 para ventana 1280×860, `HOME`/`XDG_*`
temporales, `JUPITER_CDP_PORT` opt-in al lanzar, `target/release/jupiter-rs`, CEF 158.1.1,
build release; 3 repeticiones por candidato, 10 s de reposo tras cargar y ventana de 10 s;
PSS/RSS/privada de `/proc/<pid>/smaps_rollup` y CPU en % de 1 núcleo por ticks de
`/proc/<pid>/stat`; tipos de proceso vía CDP `SystemInfo.getProcessInfo` para no confundir
renderers forkeados con zygotes). Cada repetición verifica 93 checks de DOM/JS/fetch/
iframes/requests (33 peticiones locales) y la estabilidad de `timeOrigin`; la regresión
mínima cubre F5, Ctrl+F, Ctrl+,/Ctrl+W y descarga simple (6/6 OK en todos). Detalle,
sintaxis exacta y reproducción en
[`experiments/cef-flags/REPORT.md`](../experiments/cef-flags/REPORT.md) y JSON en
`experiments/cef-flags/results/`.

| Candidato (media ± σ, 3 reps) | Procesos | Renderers | Hilos | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Ventana lista | Fixture listo* |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Baseline `master` | 12 ± 0 | 6 ± 0 | 155,67 ± 2,08 | 584,65 ± 2,43 MiB | 1500,01 ± 4,03 MiB | 385,28 ± 2,44 MiB | 0,50 ± 0,10 % | 0,88 ± 0,05 s | 6,95 ± 0,04 s |
| A: `--disable-features=…,SitePerProcess` | **10 ± 0** | **4 ± 0** | **131,67 ± 0,58** | **564,95 ± 7,39 MiB** (−3,4 %) | 1277,07 ± 7,92 MiB | **366,49 ± 7,42 MiB** (−4,9 %) | 0,60 ± 0,10 % | 0,86 ± 0,02 s | 6,90 ± 0,05 s |
| B: `--renderer-process-limit=2` | **10 ± 0** | **4 ± 0** | **131,33 ± 1,53** | 575,49 ± 3,17 MiB (−1,6 %) | 1289,68 ± 2,78 MiB | 377,08 ± 3,37 MiB (−2,1 %) | 0,56 ± 0,29 % | 0,87 ± 0,02 s | 6,84 ± 0,03 s |
| C: A+B | **8 ± 0** | **2 ± 0** | **106,67 ± 2,08** | 571,70 ± 4,57 MiB (−2,2 %) | 1072,75 ± 4,36 MiB | 387,82 ± 4,75 MiB (+0,7 %) | 0,63 ± 0,06 % | 0,84 ± 0,01 s | 7,02 ± 0,06 s |

\* Incluye la automatización `xdotool` de las 3 navegaciones; `cdp_ready` fue ~0,86–0,91 s
en todos. El proceso GPU llvmpipe de Xvfb (~193–209 MiB PSS) domina ~35 % del total y no
depende de estos flags; el RSS sumado sobreestima la memoria compartida. Los cuatro
candidatos pasaron 3/3 repeticiones y la regresión 6/6 sin crashes ni huérfanos (solo avisos
GPU `SharedImageManager::ProduceSkia` bajo llvmpipe).

**Decisión**: no se promociona ningún flag a `master`; `src/app.rs` queda idéntico a master y
los parches usados están en `experiments/cef-flags/patches/`. A es el mejor candidato
individual (−19,7 MiB PSS, −18,8 MiB privada, −2 procesos/renderers, −24 hilos) pero la
ganancia es modesta y desactiva `SitePerProcess` (menos aislamiento entre sitios/iframes);
B aporta menos memoria que A; C reduce más procesos/hilos/RSS (−33 %/−31,5 %/−28,5 %) pero no
mejora PSS frente a A, empeora la privada media y concentra 3 pestañas + 6 iframes en 2
renderers. Si se busca un «modo ligero» opt-in habría que validar A en Windows y con webs
pesadas antes de plantearlo; por ahora se queda como experimento documentado.

## Inicio con widgets, acentos/fondos/Mica y base Windows (#8–#18, Windows/Victus, 2026-12-21)

Rama `feat/fase8a-inicio-widgets` (rebasa `master` `0fec0e4`). Build release MSVC con
`scripts\build.cmd test --release --locked`: **77 pruebas OK** (66 bin + 11 `jupiter-core`),
release y tests sin warnings (se retiró el helper muerto `parse_page_text` de `jupiter-core`).
Se corrigió un error de compilación Windows en `TabPermissionHandler`:
`PermissionRequestTypes::get_raw()` devuelve `i32` en los bindings Windows y `u32` en Linux;
se normaliza con `as u32` (README fallo #20).

Medición en reposo (ventana real 1280×860 a 125 %, release, `LOCALAPPDATA` temporal aislado,
CDP apagado, ventana de 15 s tras 20 s de arranque; perfil/CEF limpio):

| Estado | Procesos | WS | Privada | CPU (% total, 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| Inicio con widgets/aurora/violeta (2026-12-21) | 5 | 307 MiB | 198 MiB | 0,14 % | 0,02 |
| Referencia #7 paleta Ctrl+K (2026-12-18) | 5 | 320 MiB | 217 MiB | 0,16 % | 0,02 |

Mismos 5 procesos: browser 125 MiB WS, GPU 79, renderer 59, utilities 28 y 16 (inicio de
ventana 309 MiB). Sin regresión medible frente a la línea base Windows (variación habitual
±15 MiB entre corridas); CPU 0,25 s en 15 s (browser 0,17 s + GPU 0,08 s). El coste de los
widgets/tema vive en el renderer existente, sin procesos extra.

Validación en vivo (CDP con `userGesture=true`, ventana real, teclado real con
`AppActivate`/`keybd_event`):
- **Reloj**: `07:53` → clic → `07:53:31` (con `title` de segundos) → clic → `07:53`; fecha
  `Lunes, 21 de diciembre de 2026`.
- **Pomodoro**: 25:00 → modo Descanso 5 (`05:00`) → Iniciar (`04:59`, `remaining=299`, barra
  0,6 %, botón Pausar) → Pausar («En pausa»/Reanudar) → fin forzado de Descanso
  («¡Descanso completado!» y vuelta a Enfoque) → fin forzado de Enfoque (sesiones 1, pasa a
  Descanso y suena la campana) → Reiniciar («Listo»).
- **Sonidos Web Audio**: en Windows el `AudioContext` está en **`state: running`** (en Xvfb
  queda `suspended` por falta de salida); Lluvia, Ruido marrón, Oleaje y Viento alternan con
  etiqueta y `aria-pressed`, volumen 55→80 % actualiza ganancia y etiqueta, Detener y segundo
  clic apagan (`current: null`, «Silencio»). Al abrir otra pestaña con `Ctrl+T` real, la
  pestaña oculta recibe `visibilitychange`, detiene el sonido y limpia la UI. La campana del
  Pomodoro movió el mismo grafo a `running`.
- **Accesos y fondos**: los 6 accesos renderizan; clic real en GitHub carga
  `https://github.com/`; océano/atardecer/negro OLED/aurora aplican tokens (`#06111a`,
  `#17100e`, `#050608` con glows transparentes) y persisten `page_theme` en `config.txt`;
  el enlace «Ajustes» del inicio abre la página.
- **Ajustes/Apariencia**: acento azul (`--accent:#3f8cff`), esmeralda (`#23b58a`), fondo
  océano y Mica guardados en `config.txt`; «Restablecer» vuelve a `accent=violet`,
  `page_theme=aurora`, `mica=0`; `Ctrl+,` real abre Ajustes en pestaña nueva y `Ctrl+W` la
  cierra; `Ctrl+T` abre inicio y los sonidos se paran al ocultar la anterior.
- **Mica (Windows 11 26H2, build 26300)**: `DwmGetWindowAttribute` confirma
  `DWMWA_USE_IMMERSIVE_DARK_MODE` (20)=1, `DWMWA_WINDOW_CORNER_PREFERENCE` (33)=2 y
  `DWMWA_SYSTEMBACKDROP_TYPE` (38) que alterna 2 con `mica=1` ↔ 1 con `mica=0` (llamada
  aceptada). En esta build los atributos 34–36 (borde/caption/texto) y 1029 devuelven
  `0x80070057` (se ignoran). Capturas de ventana con Mica on/off sobre la misma página:
  **0 píxeles de diferencia** porque las vistas hijas de CEF Views pintan fondo opaco; se
  mantiene opt-in (`mica=0`) y sin promocionar como efecto visual.
- Capturas Windows: `docs/capturas/despues-inicio-widgets-windows.png`,
  `despues-inicio-acento-windows.png` (fondo océano, acento azul y lluvia activa) y
  `despues-ajustes-apariencia-windows.png`.
- **Pendiente en vivo en Windows**: cerrado el 2026-12-21 en las tres secciones siguientes
  (DevTools, Memory Saver v3, descargas nativas y smoke de `EngineBackend`); el workspace
  `jupiter-core` y los 77 tests compilan/pasan en MSVC.

## DevTools integrado + CDP opt-in — Windows/Victus (2026-12-21)

Rama `feat/validacion-windows-gabriel-windows` sobre `master` `1ce3301`; release MSVC. Medición
con ventana real y perfil `LOCALAPPDATA` temporal aislado, CDP apagado, ventana de 10 s:

| Estado | Procesos | WS | Privada | CPU (% total, 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| DevTools cerrado (baseline) | 5 | 319 MiB | 255 MiB | 0,62 % | 0,08 |
| DevTools abierto (`F12`) | 6 | 589 MiB | 397 MiB | 0,01 % | 0,00 |
| Cerrado tras usarlo | 5 | 389 MiB | 253 MiB | 0,20 % | 0,02 |

- Abrir DevTools suma **1 proceso renderer** (`172 MiB` WS iniciales; +270 MiB WS y +142 MiB
  privada en esta corrida, GPU 82→132 y browser 121→145). Al cerrarlo vuelven 5 procesos; GPU
  y browser retienen ~44/18 MiB de caché (mismo patrón que Linux: 6→6 procesos pero +64,6 MiB
  PSS tras uso).
- **En vivo en Windows** (teclado real `keybd_event` + foco Win32):
  - `F12` abre DevTools (ventana `DevTools - data:...`, 6 procs) y `F12` desde la ventana
    principal lo cierra (5 procs).
  - `Ctrl+Mayús+I` abre/cierra; `Ctrl+Mayús+J` abre/enfoca sin anidar (sigue habiendo una sola
    ventana `DevTools` y 6 procs).
  - Con el foco en la ventana DevTools, `F12` y `Ctrl+Mayús+I` la cierran (el renderer extra
    desaparece: 6→5).
  - Clic derecho sobre la página → menú contextual nativo (`Inspeccionar elemento` al final) →
    `End` + `Enter` abre DevTools con `panel=elements` en la URL del frontend
    (`devtools://devtools/bundled/devtools_app.html?...&panel=elements`, 6 procs).
- Captura: `docs/capturas/despues-devtools-windows.png` (Elements abierto en la tarjeta GitHub).

## Memory Saver v3 — Windows/Victus (2026-12-21)

Release MSVC, perfil/`LOCALAPPDATA` y `USERPROFILE` temporales aislados, servidor local
`127.0.0.1:8799` y `localhost:8799`, ventana de 10 s tras 8 s de reposo; sin CDP durante la
medición. 3 pestañas (Ajustes activo + 2 webs locales de fondo):

| Estado | Procesos | WS | Privada | CPU (% total, 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| 3 pestañas despiertas | 7 | 411 MiB | 225 MiB | 0,12 % | 0,01 |
| 2 dormidas (`sleep_after_secs=2`) | 5 | 324 MiB | 209 MiB | 0,00 % | 0,00 |

- **Δ −2 procesos, −87 MiB WS, −16 MiB privada**; `paging.bin` gzip de **262 B** con 2 registros
  (en la prueba previa con 1 página del formulario: 257 B; cabecera `JPG1` + snapshot).
- **En vivo**:
  - `sleep_never_add=localhost` en Ajustes/`set?...` guardó `sleep_never=localhost` y
    `sleep_after_secs=2` en `config.txt`: el tick durmió la pestaña `127.0.0.1:8799/form` y
    mantuvo despierta `localhost:8799/never` (mismo patrón que Linux).
  - Snapshot del formulario antes de dormir: `nombre="Ada Lovelace"`, `notas="hola mundo"`,
    `select color="azul"` (índice 2), checkbox `acepto=true`, radio `plan=b`, scroll `900`;
    **no** incluyó la contraseña (`secreto`) ni el campo oculto modificado.
  - Al despertar con `Ctrl+Tab` se recreó el renderer (6→7 procs) y el script de restauración
    recuperó scroll 900, los 5 controles, `clave=""` y el hidden volvió a su valor HTML inicial
    (`no-debe-guardarse`, no el modificado). `paging.bin` se mantiene para las dormidas.
  - Indicador nativo full-width 1600×1075: `◌ 2 · ~33 MB` (Windows usa la variación de RAM
    disponible como respaldo al no tener PSS de `/proc`; el ΔWS externo fue 87 MiB) y las
    pestañas dormidas muestran `◌` en la barra.
- Captura: `docs/capturas/despues-memory-saver-v3-windows.png`.

## Descargas nativas — Windows/Victus (2026-12-21)

Release MSVC, `USERPROFILE` temporal aislado (`...\win-msv3\profile`), servidor local
`127.0.0.1:8799`; la carpeta real del usuario no se tocó.

- `/file` (`Content-Disposition: attachment; filename="informe final.txt"`) →
  `informe final.txt` (20 B). `/second` (mismo nombre) → `informe final (1).txt` (20 B): el
  permiso `MULTIPLE_DOWNLOADS` se acepta y **no** se pide diálogo ni se cancela la segunda.
- `/evil` (`filename="../../evil.txt"`) → `_.._evil.txt` (4 B) **dentro** de `Downloads`, sin
  escribir fuera. `/reserved` (`filename="CON.txt"`) → `_CON.txt` (9 B), nombre reservado
  saneado.
- `/slow` (320 KB en 10 trozos de 32 KB cada 250 ms) → `lento.bin` y luego `lento (1).bin`
  (320 KB cada uno). Durante la descarga el botón mostró progreso **`↓ 6 · 40%`**; al terminar
  queda en `↓ 6`.
- Botón nativo `↓ 6` con layout completo y visible en ventana 1600×1075 (@125 %) a la derecha de
  memoria y a la izquierda de `Escudos · 0`; hover muestra tooltip
  `Descargas: aún no hay descargas en esta sesión (clic para ver la página)` (capturado en
  sesión nueva sin descargas) y, con descargas, `Descargas: N en esta sesión · M en curso / Última / Carpeta`.
- Clic real en el botón (x≈1326, y≈100 relativos) abre la pestaña `Descargas` con los 6
  registros en estado `Completada`, ruta completa dentro de `...\profile\Downloads`, tamaño
  (`20 B`, `9 B`, `4 B`, `320.0 KB`…) y porcentaje 100 %. `Ctrl+K → Descargas`
  (`jupiter.invalid/palette?action=downloads`) también navega a la página (estado vacío en la
  sesión nueva).
- Extras de Windows respecto a Linux: se corrigió `get_raw() as u32` (README #20) y se midió el
  layout del botón en 125 % (sin recortes).
- Capturas: `docs/capturas/despues-descargas-windows.png` (barra con `↓ 6` y `◌ 2 · ~33 MB`) y
  `docs/capturas/despues-descargas-pagina-windows.png` (página con los 6 registros).

## Smoke de `EngineBackend` — Windows/Victus (2026-12-21)

Release MSVC sobre `master` `1ce3301`, perfil temporal aislado, teclado real Win32 + CDP para
inspección. Sin cambios de código: todas las operaciones del trait y los eventos neutrales
respondieron en Windows.

- **`navigate`**: `Ctrl+L` + URL `http://127.0.0.1:8799/b?x=1` + Enter → título `Página B`,
  URL exacta y título de ventana `Página B - Jupiter Rust` (eventos `TitleChanged`/`UrlChanged`).
  `document.title='Titulo Evento'` actualizó el título nativo (`Titulo Evento - Jupiter Rust`).
- **`reload`**: `F5` recargó la página (se perdió `window.__marker` y volvió el título original).
- **`go_back`/`go_forward`**: tras dos navegaciones (`/never?fromnav=1` y `/b?x=2`), `Alt+←`
  volvió a `/never?fromnav=1` y `Alt+→` regresó a `/b?x=2` (historial propio en Rust).
- **`zoom`**: `Ctrl++` cambió `devicePixelRatio` 1,25 → 1,369 e `innerWidth` 1266 → 1156;
  `Ctrl+0` volvió a 1,25/1266.
- **`find`/`stop_find`**: `Ctrl+F` + texto `B` mostró la barra nativa con `1 / 1`, resaltó la
  coincidencia y `Esc` cerró la barra.
- **`execute_script`**: ejercitado por el snapshot/restauración de Memory Saver v3 (arriba).
- **Eventos**: `NewTabRequested` con `window.open('.../b?popup=1')` abrió una pestaña nueva y
  la activó; `LoadingChanged`/`TitleChanged`/`UrlChanged` se reflejaron al navegar/recargar;
  `FindResult` alimentó el contador `1 / 1`; `SleepSnapshot` y `MediaPlayingChanged` ya se
  validaron con Memory Saver v3 y la campaña de widgets.
- **CDP opt-in**: se mantuvo `JUPITER_CDP_PORT` solo para automatización; la medición de
  DevTools se hizo con CDP apagado. Sin procesos extra por el smoke.

## PoC WebView2 159 en Windows — `experiments/webview2-windows` (experimental, sin merge, 2026-12-21)

Rama `experiments/webview2-windows` (`c8e0f45`), crate `jupiter-webview2-poc` con
`webview2-com = "=0.39.1"` y `windows = "0.62.2"` (`WebView2LoaderStatic`), Rust 1.100.1,
runtime del sistema **Microsoft Edge WebView2 Runtime 159.0.4402.72** (921 archivos / 1143 MB
compartidos, no empaquetado), ventana Win32 mínima con una vista y viewport 1582×942 físicos
(1266×754 CSS @125 %, igual que CEF). Informe completo:
`experiments/webview2-windows/REPORT.md` en la rama; captura
`docs/capturas/despues-webview2-poc-windows.png`. Ejecutable propio: **409 088 B** frente a
~435 MB / 243 archivos del runtime CEF (solo `libcef.dll` 288,5 MB).

| Escenario (Windows/Victus, release, 15 s en reposo salvo indicación) | Procesos | WS | Privada | CPU (% total 12 hilos) | De un núcleo |
|---|---:|---:|---:|---:|---:|
| CEF · nueva pestaña (referencia `cdaa65b`) | 5 | 307 MiB | 198 MiB | 0,14 % | 0,02 |
| WebView2 159 · nueva pestaña interna | 7 | 327 MiB | **159 MiB** | 0,19 % | 0,02 |
| WebView2 159 · `example.com` limpio | 7 | 338 MiB | 160 MiB | 0,03 % | 0,00 |
| CEF · YouTube 4K60 AV1 (referencia Windows) | 7 | 1289 MiB | 1147 MiB | 1,89–2,09 % | 0,23–0,25 |
| WebView2 159 · YouTube 1080p60 AV1 | 8 | 979 MiB | 686 MiB | 1,74 % | 0,21 |
| WebView2 159 · YouTube 4K60 AV1 (2ª ventana) | 8 | **1103 MiB** | **844 MiB** | 3,53 % | **0,42** |

- **Arranque**: WebView2 nueva pestaña `NAV_DONE` interno 439 ms / externo desde
  `Start-Process` **608 ms**; con `example.com` 806/886 ms. CEF externo hasta título
  `Nueva pestaña - Jupiter Rust` con perfil temporal nuevo: 1663 ms (señales de listo
  distintas: título nativo vs `NavigationCompleted`; misma máquina/perfil nuevo, comparación
  aproximada).
- **Capacidades y compatibilidad en vivo** (CDP opt-in con `JUPITER_WV2_CDP_PORT=9222`):
  `example.com` 0,7 s; `es.wikipedia.org/wiki/Wikipedia:Portada` 1,2 s / 368 enlaces;
  `github.com` 2,5 s; `news.ycombinator.com` 0,8 s; YouTube 4K60 AV1 real
  (`av01.0.13M.08 (401) / opus (251)`, 3840×2160@60, **1 frame perdido/15 s** tras asentar
  calidad) y 1080p60 (`av01.0.09M.08 (399) / opus (251)`, 0 perdidos en la comprobación).
  `mediaCapabilities.decodingInfo` da `powerEfficient=true` para **H.264 1080p60**, **AV1
  4K60** y **VP9 4K60** (`MediaSource.isTypeSupported` H.264/AV1/VP9 true; UA
  `Chrome/159.0.0.0 Edg/159.0.0.0`), frente al build oficial de CEF sin H.264/AAC y con VP9
  4K `powerEfficient=false`.
- **Inyección y bloqueo**: `AddScriptToExecuteOnDocumentCreated` dejó
  `window.__JUPITER_WV2_INIT__=1` y ocultó `#cookie-banner`/`#AC_ad` (`display:none`);
  `WebResourceRequested` respondió 403 a `http://127.0.0.1:8799/ad.png` **antes de red** (el
  servidor local no recibió la petición) mientras `/ok.svg` cargó; formulario y `localStorage`
  funcionan; atajos propios `F5`, `Alt+←/→`, `F12` y `window.open` → misma vista tras
  `WM_SETFOCUS`/`MoveFocus`. Cierre limpio: 0 procesos `jupiter-webview2-poc` y 0
  `msedgewebview2.exe` de la PoC.
- **Memoria retenida tras vídeo**: navegar de YouTube a `example.com` en la misma vista dejó
  9 procesos / 908 MiB WS (el renderer conservó ~300 MB privados del vídeo); en proceso nuevo
  `example.com` queda en 7 / 338 MiB. La PoC no tiene aún Memory Saver/paginación.
- **Decisión**: **no promocionar** como backend principal ni mergear a `master`. La puerta pide
  ≥30 % menos RAM/PSS y procesos que CEF: en reposo son 7 vs 5 procesos y +20 MiB WS, y en
  4K60 gasta 0,42 vs 0,24 de un núcleo (+~75 % CPU) aunque use menos WS/privada (−15 % / −26 %)
  y AV1 por hardware. Gana en distribución (409 KB vs 435 MB), arranque (~1 s menos) y
  códecs/H.264-AAC/VP9-AV1 hardware. Se queda como laboratorio Windows / posible modo ligero
  si se acepta el runtime de Edge; integración futura en `EngineBackend` y tuning de flags
  quedan como siguientes pasos en `experiments/webview2-windows/README.md`.

## Núcleo compartido — tema, historial y marcadores (2026-12-21, sin cambio de rendimiento)

PR #22 (`bf3dc00`): extracción pura a `jupiter-core` de `page_theme`, `history`, `bookmarks` y
el generador `data:` (`html`), con `page_start`/`brand(tag)` parametrizables, render con
`Config` + etiqueta de motor y fachadas CEF en `src/`. No hay medición nueva de RAM/CPU/PSS
porque no cambia el HTML/CSS ni el formato en disco ni el flujo del binario; sirve para
reutilizar estas páginas desde Servo/WebView2. Validación Windows/Victus: `scripts\build.cmd
test --release --locked` **82 tests OK** (53 bin + 29 `jupiter-core`; antes 77 = 66+11),
`build --release --locked` sin warnings; `cargo fmt` no disponible en el toolchain.

## Núcleo compartido — Escudos (2026-12-21, sin cambio de rendimiento)

PR #24 (`94e59cf`): `shields.rs` y `filters.txt` pasan íntegros a `crates/jupiter-core/`
(`src/main.rs` reexporta `shields`; `adblock`/`base64`/`ureq` en core, `jupiter-rs` conserva
`base64`/`ureq` para favicons). Sin cambios de API, filtros, caché ni comportamiento; no hay
medición nueva de RAM/CPU/PSS. Validación Windows/Victus: `scripts\build.cmd test --release`
**82 tests OK** (49 bin + 33 `jupiter-core`, los 4 de Escudos movidos al core),
`build --release --locked` sin warnings.

## Núcleo compartido — Juegos (2026-12-21, sin cambio de rendimiento)

PR #26 (`f10a937`): `games.rs` (2048 y Serpiente) pasa a `crates/jupiter-core/src/games.rs` con
`render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF en
`src/games.rs`; `TITLE`, HTML/CSS/JS y el formato de la URL `data:` no cambian, así que no hay
medición nueva de RAM/CPU/PSS. Validación Windows/Victus: `scripts\build.cmd test --release`
**83 tests OK** (47 bin + 36 `jupiter-core`, los 2 de Juegos movidos al core + 1 puro de
tema/marca), `build --release --locked` sin warnings.

## Núcleo compartido — Paleta (2026-12-21, sin cambio de rendimiento)

PR #28 (`d6e7e73`): `palette.rs` (paleta de comandos Ctrl+K) pasa a
`crates/jupiter-core/src/palette.rs` con `render_page(tabs, bookmarks, history, search_name,
&Config)`/`page_url(tabs, search_engine, &Config)` y fachada CEF en `src/palette.rs`;
`TITLE`, `ACTION_PREFIX`, HTML/CSS/JS y el formato de la URL `data:` no cambian, así que no
hay medición nueva de RAM/CPU/PSS. Validación Windows/Victus: `scripts\build.cmd test
--release --locked` **84 tests OK** (44 bin + 40 `jupiter-core`, los 3 de Paleta movidos al
core + 1 puro de tema/cabecera), `build --release --locked` sin warnings.

## `EngineBackend` — DevTools e inspección (2026-12-21, sin cambio de rendimiento)

PR #30 (mergeado, `c9032bf`, `38a0a0a`): `show_dev_tools(tab_id, Option<(i32, i32)>)` y `toggle_dev_tools(tab_id)`
pasan a `EngineBackend`/`CefBackend` con la misma lógica CEF (`BrowserSettings`, `DevToolsClient`,
`Point { x, y }`, `has_dev_tools`/`close_dev_tools`); `browser.rs`/`client.rs` delegan en el backend
resolviendo el `tab_id` (nuevo helper `tab_id_for_browser` sobre `browser_to_tab`). No hay medición
nueva de RAM/CPU/PSS porque no cambia el flujo ni la ventana de DevTools; sirve para que
WebView2/Servo implementen inspección sin tipos CEF en la interfaz. Validación Windows/Victus:
`scripts\build.cmd test --release --locked` **84 tests OK** (44 bin + 40 `jupiter-core`; test de
despacho de `FakeBackend` ampliado con `ShowDevTools` `Some((12, 34))`/`None` y `ToggleDevTools`),
`build --release --locked` sin warnings, `git diff --check` limpio; sin smoke en vivo.

## Núcleo compartido — Memoria (2026-12-21, sin cambio de rendimiento)

PR #32 (mergeado, `0e3d54f`, `c0490bf`): `memory.rs` (RAM disponible con `GlobalMemoryStatusEx` en Windows
y `/proc/meminfo` en Linux, huella PSS en Linux, `indicator_text`, `lru_order` y
`under_pressure`) pasa de `src/memory.rs` a `crates/jupiter-core/src/memory.rs`
(`pub mod memory;`) y se reexporta desde `src/main.rs` (`config, memory, page_state, shields`),
así que los call sites `crate::memory::*` de `browser.rs`/`native_ui.rs` no cambian. Sin
dependencias nuevas ni CEF/UI, y con FFI, lógica y los 3 tests intactos; no hay medición nueva
de RAM/CPU/PSS porque no cambia el binario ni el comportamiento. Validación Windows/Victus:
`scripts\build.cmd test --release --locked` **84 tests OK** (41 bin + 43 `jupiter-core`, los 3
de Memoria movidos al core; antes 84 = 44 bin + 40 core), `build --release --locked` sin
warnings, `git diff --check` limpio.

## Núcleo compartido — Descargas (2026-12-21, sin cambio de rendimiento)

PR #34 (mergeado, `c53c3f4`, `a71a01e`): `downloads.rs` (guardado en `~/Downloads`/`%USERPROFILE%\Downloads`
con nombre saneado y único, estado en memoria, página `Descargas`, indicador `↓ N` y tooltip)
pasa de `src/downloads.rs` a `crates/jupiter-core/src/downloads.rs` (`pub mod downloads;`, entre
`config` y `games`) con `render_page(records, dir, &Config, brand_tag)` y
`page_url(&Config, brand_tag)` usando `page_theme::page_start_config`/`brand` y `html::data_url`;
`src/downloads.rs` queda como fachada CEF fina que inyecta `current_config()` y `BRAND_TAG` y
reexporta `begin_download`, `update_download`, `summary`, `indicator_text` y `tooltip_text`.
`browser.rs`/`client.rs`/`native_ui.rs` no cambian; se retira `page_theme::page_start` (sin uso
en el binario). Sin dependencias nuevas, CEF/UI ni medición nueva de RAM/CPU/PSS porque no cambia
el binario ni el comportamiento. Validación Windows/Victus: `scripts\build.cmd test --release
--locked` **85 tests OK** (38 bin + 47 `jupiter-core`; los 3 tests de Descargas movidos al core
más 1 puro de tema/marca; antes 84 = 41 bin + 43 core), `build --release --locked` sin warnings,
`git diff --check` limpio.

## Núcleo compartido — Nueva pestaña (2026-12-21, sin cambio de rendimiento)

PR #36 (mergeado, `c1f5ad0`, `4b2b040`, 2026-12-21):
`newtab.rs` (inicio con widgets: buscador configurado, 6 accesos, reloj, Pomodoro, 4 sonidos
Web Audio y selector de fondo) pasa de `src/newtab.rs` a `crates/jupiter-core/src/newtab.rs`
(`pub mod newtab;`, entre `memory` y `page_state`), sin CEF ni estado global.
`render_page(cfg, brand_tag)` usa `page_theme::page_start_config`/`search_icon`/`BACKGROUNDS`
y solo sustituye la etiqueta fija del `<span class="pill">` (`escape_attr(brand_tag)`), así que
con `"RUST · CEF VIEWS"` el HTML/CSS/JS queda byte a byte igual; `page_url(cfg, brand_tag)` usa
`html::data_url` y `apply_action_to` queda puro. `src/newtab.rs` es fachada CEF fina que
reexporta `ACTION_PREFIX`/`TITLE`/`apply_action_to`, conserva `PAGE_BRAND_TAG`,
`render_page(&Config)`, `page_url()` y `handle_action(url)` sobre `state::STATE`/`config::save`;
`client.rs`/`state.rs`/`browser.rs` no cambian y `src/page_theme.rs` retira el reexport
`search_icon` sin uso. Sin dependencias nuevas ni cambios de comportamiento, no hay medición
nueva de RAM/CPU/PSS. Validación Windows/MSVC: `scripts\build.cmd test --release --locked`
**86 tests OK** (34 bin + 52 `jupiter-core`; los 4 tests puros de `newtab` movidos al core más
1 puro de marca parametrizable/escapada; antes 85 = 38 bin + 47 core), `build --release --locked`
sin warnings y `git diff --check` limpio.

## Núcleo compartido — Ajustes (2026-12-21, sin cambio de rendimiento)

PR #38 (mergeado, rama `feat/core-settings-gabriel-windows`, código `d67c2e5`, 2026-12-21):
`settings.rs` (página interna Ajustes `Ctrl+,`: Memory Saver con `sleep_never`, buscador, barra
de marcadores, Apariencia con acentos/fondos/Mica, Escudos y reset) pasa de `src/settings.rs` a
`crates/jupiter-core/src/settings.rs` (`pub mod settings;`, entre `page_theme` y `shields`), sin
CEF ni estado global. `render_page(cfg, brand_tag)` usa `page_theme::page_start_config("Ajustes",
PAGE_STYLE, cfg)` y `page_theme::brand(brand_tag)` (mismo HTML/CSS/JS byte a byte con
`"Rust · CEF"`), `page_url(cfg, brand_tag)` usa `html::data_url` y `apply_query_to` queda puro e
intacto (reset, memory_saver, sleep_after_secs, min_free_mb, sleep_never_add/remove,
search_engine, shields_enabled, show_bookmarks_bar, page_theme, accent y mica). `src/settings.rs`
es fachada CEF fina con `page_url()` (`page_theme::current_config()` + `BRAND_TAG`) y
`handle_action(url)` sobre `state::STATE`, `shields`, `config::save` y `native_ui`;
`client.rs`/`browser.rs`/`state.rs` no cambian. Se retiran de `src/page_theme.rs` los reexports
`ACCENTS`/`BACKGROUNDS` que quedaron sin uso. Sin dependencias nuevas ni cambios de
comportamiento: no hay medición nueva de RAM/CPU/PSS. Validación Windows/MSVC:
`scripts\build.cmd test --release --locked` **87 tests OK** (30 bin + 57 `jupiter-core`; los 4
tests puros de Ajustes movidos al core más 1 puro de marca parametrizable; antes 86 = 34 bin + 52
core), `build --release --locked` sin warnings y `git diff --check` limpio.

## Núcleo compartido — Autocompletado (2026-12-21, sin cambio de rendimiento)

PR #40 (mergeado, `2e191ea`, `13e4907`, 2026-12-21):
`autocomplete.rs` (sugerencias de la barra: historial + marcadores, ★, dedupe y límite) pasa de
`src/autocomplete.rs` a `crates/jupiter-core/src/autocomplete.rs` (`pub mod autocomplete;`, antes
de `bookmarks`) y se reexporta en `src/main.rs` (`autocomplete, config, memory, page_state,
shields`); `native_ui.rs` y `state.rs` no cambian. Los `use crate::bookmarks::Bookmark` y
`crate::history::HistoryEntry` resuelven dentro del core; sin CEF/UI/estado ni dependencias
nuevas. Se conservan intactos `Suggestion`, `MAX_SUGGESTIONS`, `suggestions`, helpers y sus 5
tests; se retiran los reexports `Bookmark`/`HistoryEntry` sin uso de `src/bookmarks.rs` y
`src/history.rs` para quedar sin warnings. Sin cambios de comportamiento: no hay medición nueva
de RAM/CPU/PSS. Validación Windows/MSVC: `scripts\build.cmd test --release --locked`
**87 tests OK** (25 bin + 62 `jupiter-core`; antes 87 = 30 bin + 57 core), `build --release
--locked` sin warnings y `git diff --check` limpio.

## Núcleo compartido — Página de Escudos (2026-12-21, sin cambio de rendimiento)

PR #42 (mergeado, `1437dc0`, `a22eb35`, 2026-12-21): `shields_page.rs` (página interna de Escudos: sitio actual, stats, filtros
de página, allowlist y reset de contadores) pasa de `src/shields_page.rs` a
`crates/jupiter-core/src/shields_page.rs` (`pub mod shields_page;`, después de `shields`), sin
CEF ni estado global; usa `config::{self, Config}`, `shields::BlockStats` y `html::data_url`.
`parse_action(url)` reconoce `https://jupiter.invalid/shields?...` y normaliza el sitio;
`render_page(site_norm, cfg, total, site_stats, allowlist, engine_kind, site_allowed, brand_tag)`
y `page_url(...)` usan `page_theme::page_start_config("Escudos", PAGE_CSS, cfg)` y
`page_theme::brand(brand_tag)` (HTML/CSS/JS byte a byte igual con `"Rust · CEF"`);
`apply_action_to` conserva su comportamiento exacto. `src/shields_page.rs` queda como fachada
CEF fina: `page_url(site)` copia config/Shields bajo `state()`, suelta el Mutex antes de
renderizar y usa `BRAND_TAG` + `jupiter_core::html::data_url`; `handle_action(url)` aplica
`apply_action_to` sobre `STATE`/`shields`, guarda `config.txt` si cambia, resetea stats si toca
y llama a `native_ui::refresh_all()` tras soltar el lock; `browser.rs`/`client.rs`/`native_ui.rs`
no cambian. Se retiran `page_start_config`/`brand` sin uso de `src/page_theme.rs` y
`html_data_url` sin uso de `src/state.rs`. Sin dependencias nuevas ni cambios de comportamiento:
no hay medición nueva de RAM/CPU/PSS. Validación Windows/MSVC: `scripts\build.cmd test
--release --locked` **88 tests OK** (22 bin + 66 `jupiter-core`; los 3 tests de Escudos movidos
al core más 1 puro de marca/`parse_action`; antes 87 = 25 bin + 62 core), `build --release
--locked` sin warnings y `git diff --check` limpio.

## Núcleo compartido — Favicons (2026-12-21, sin cambio de rendimiento)

PR #44 (mergeado, `9901b1c`, `549ddee`, 2026-12-21):
`favicon.rs` (candidatos, descarga con `ureq`, caché por URL y decodificación con `image` a
16 y 32 px RGBA premultiplicado) pasa de `src/favicon.rs` a
`crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre `downloads` y `games`) y se
reexporta en `src/main.rs` (`autocomplete, config, favicon, memory, page_state, shields`);
`browser.rs`, `native_ui.rs` y `state.rs` siguen usando `crate::favicon::...` sin cambios.
Se conservan intactos `FaviconData`, `MAX_BYTES`/`MAX_CANDIDATES`/`FETCH_TIMEOUT`, `origin_of`,
`candidates`, `data_url_bytes`, `fetch_bytes`, `decode_icon`, `premultiply`, `fetch`, caché,
`User-Agent`, límites y los 4 tests; solo se ajusta el comentario de cabecera para no
presentarlo como exclusivo de CEF (`CefImage`, WebView2, Servo). `image` pasa a
`crates/jupiter-core/Cargo.toml` y el binario queda solo con `cef` + `jupiter-core` (se
retiran `image`, `base64` y `ureq`, ya sin uso en el binario); `Cargo.lock` actualizado. Sin
cambios de comportamiento: no hay medición nueva de RAM/CPU/PSS. Validación Windows/MSVC:
`scripts\build.cmd test --release --locked` **88 tests OK** (18 bin + 70 `jupiter-core`; los 4
tests de favicon pasan al core; antes 22 bin + 66 core), `build --release --locked` sin
warnings y `git diff --check` limpio.

## `EngineBackend` - Descargas y permisos (2026-12-21, sin cambio de rendimiento)

PR #48 (mergeado, `6c9c3d0`, `4abd391`, rama `feat/engine-downloads-gabriel-windows`):
`EngineBackend` suma `begin_download(tab_id, id, url, suggested) -> Option<String>`,
`update_download(tab_id, id, url, suggested, received, total, percent, complete, canceled,
interrupted)` y `allow_permission(tab_id, kind) -> bool` (sin tipos CEF). `CefBackend` delega
en la fachada `src/downloads.rs` (`jupiter_core::downloads`) y acepta solo
`"multiple_downloads"`; `TabDownloadHandler`/`TabPermissionHandler` reciben `tab_id` desde
`TabClient` y llaman al backend conservando `can_download=1`, `cont(ruta, 0)`,
`refresh_downloads_indicator()` y el cast `get_raw() as u32`. `FakeBackend`/`Call` con
`BeginDownload`/`UpdateDownload`/`AllowPermission` y test de despacho ampliado. Refactor sin
cambio de comportamiento: no hay medición nueva de RAM/CPU/PSS. Validación Windows/MSVC:
`scripts\build.cmd test --release --locked` **88 tests OK** (18 bin + 70 `jupiter-core`; sin
cambio de conteo), `build --release --locked` sin warnings y `git diff --check` limpio; sin
smoke en vivo.

## Núcleo compartido — YouTube y atajos puros (2026-12-21, sin cambio de rendimiento)

PR #50 (mergeado, `15b951c`, `6d66cc7`, rama `feat/core-shortcuts-youtube-gabriel-windows`):
`src/youtube.rs` pasa a `crates/jupiter-core/src/youtube.rs` (`pub mod youtube;`, tras
`shields_page`) con `YT_ADBLOCK_SCRIPT` y su comentario idénticos byte a byte y se reexporta en
`src/main.rs` (`pub use jupiter_core::{autocomplete, config, favicon, memory, page_state,
shields, youtube};`); `src/app.rs` sigue usando `crate::youtube::YT_ADBLOCK_SCRIPT` sin
cambios. La parte pura de `src/shortcuts.rs` pasa a `crates/jupiter-core/src/shortcuts.rs`
(`pub mod shortcuts;`, entre `shields_page` y `youtube`) con las constantes privadas de
modificadores/teclas virtuales, `Command`, `command_for` y los 10 tests puros de `command_for`.
`src/shortcuts.rs` queda como fachada CEF: `pub use jupiter_core::shortcuts::{Command,
command_for};`, `handle` (filtro KEYUP/CHAR y `FLAG_IS_REPEAT`) y `run` con el mismo despacho a
`browser`/`native_ui`, conservando solo su test de `handle`. Sin dependencias nuevas ni CEF en
el core, sin cambios de comportamiento: no hay medición nueva de RAM/CPU/PSS. Validación
Windows/MSVC: `scripts\build.cmd test --release --locked` **88 tests OK** (18 bin + 70
`jupiter-core`; sin cambio de conteo: 10 tests de atajos pasan de la fachada al core),
`build --release --locked` sin warnings y `git diff --check` limpio.

## `EngineBackend` - Inyección de Escudos y snapshot (2026-12-21, sin cambio de rendimiento)

PR #46 (mergeado, `2cb67c2`, `8d76fd8`):
`EngineBackend` suma `inject_shields(tab_id) -> bool` y `restore_snapshot(tab_id) -> bool`
(sin tipos CEF); `CefBackend::inject_shields` lee la URL del frame principal, clona `shields`
de `state()` soltando el Mutex antes de tocar CEF y ejecuta `page_injection` con origen
`jupiter://shields/page.js`; `restore_snapshot` consume `take_restore_snapshot(tab_id)`,
genera `restore_script(&snapshot)` y lo ejecuta vía `execute_script` con origen
`jupiter://memory/restore.js`. `client.rs`: retirado `inject_shields_page`; `TabLoadHandler`
solo con `tab_id` (sin `Arc<Shields>`), `on_load_start`/`on_load_end` filtran frame principal
y delegan en el backend (en `on_load_end`, snapshot antes que Escudos; sin subframes).
`FakeBackend`/`Call` con `InjectShields(u32)`/`RestoreSnapshot(u32)` y test de despacho
ampliado. Refactor sin cambio de comportamiento: no hay medición nueva de RAM/CPU/PSS.
Validación Windows/MSVC: `scripts\build.cmd test --release --locked` **88 tests OK** (18 bin +
70 `jupiter-core`; sin cambio de conteo), `build --release --locked` sin warnings y
`git diff --check` limpio; sin smoke en vivo.

## Barra nativa más ostentosa (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #52 (`feat/chrome-ostentoso-gabriel-windows`, commit de código `9bfae4c`): rediseño visual de
`src/native_ui.rs`, `src/icons.rs`, `src/win_chrome.rs`, `src/state.rs` y `src/browser.rs` para
acercar la barra CEF Views al cuidado del Jupiter Electron. Incluye orbe de Jupiter 26×26 con
gradiente radial (`orb_pixels`), pestaña activa tipo pill tintada dinámicamente con el acento
(contenido de la pestaña reconstruido al cambiar activo/acento), barra de pestañas de 44 px,
toolbar de 56 px con botones en chips oscuros, campo de direcciones más ancho, chips de
Escudos/Memory/Descargas en azul profundo, sugerencias con selección tintada y caption/borde DWM
alineados. Añadidos 2 tests puros (`orb_has_gradient_center_and_transparent_corners` y
`mix_color_blends_accent_and_keeps_alpha`). Validación Windows/Victus: `scripts\build.cmd test
--release --locked` **90 tests OK** (10 bin + 80 `jupiter-core`), `build --release --locked` sin
warnings, `git diff --check` limpio; smoke visual en ventana real 1280×860 @125 % (5 procesos
`jupiter-rs`, perfil temporal aislado) y captura `docs/capturas/despues-barra-ostentosa-windows.png`.
Sin cambio de arquitectura ni de procesos persistentes; no se midió una regresión de CPU/RAM
específica por ser un cambio de estilo de widgets.

## Ciclo de vida de pestañas en `EngineBackend` (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #53 (`feat/engine-lifecycle-gabriel-windows`, commit de código `45b622c`): `EngineBackend`
suma `attach_view(tab_id, url) -> bool`, `show_view(tab_id) -> bool`,
`detach_view(tab_id) -> bool` y `close_all_views() -> usize`. `CefBackend` encapsula la creación
y adjuntado oculto del `BrowserView` (cliente/delegado de pestaña en `engine.rs`), el cambio de
visibilidad al activar pestaña, el desmontaje de la vista y cierre del renderer al dormir o
cerrar pestaña, y el cierre de todos los navegadores devolviendo `browser_count`. `browser.rs`
delega en el backend (`open_tab`, `wake_tab`, `activate_tab`, `finish_sleep`, `close_tab`,
`close_all_browsers`) y conserva estado de pestañas, historial, Memory Saver y la decisión de
salir. `FakeBackend`/`Call` ampliados con `AttachView`/`ShowView`/`DetachView`/`CloseAllViews` y
test de despacho. Validación Windows/Victus: `scripts\build.cmd test --release --locked` **90
tests OK** (10 bin + 80 `jupiter-core`), `build --release --locked` sin warnings, `git diff
--check` limpio; smoke en vivo con ventana real (perfil temporal aislado, 5 procesos
`jupiter-rs`): arranque, `Ctrl+T` (crear/activar vista) y `Ctrl+W` (soltar vista/cerrar pestaña)
sin crashes. Refactor sin cambio de arquitectura ni de procesos persistentes; no hay medición
nueva de RAM/CPU/PSS.

## Ventana/sesión en `EngineBackend` (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #54 (`feat/engine-window-gabriel-windows`, commit de código `03b434d`): `EngineBackend`
suma `create_main_window() -> bool` (crea la ventana principal con `MainWindowDelegate`, que
construye la UI nativa y restaura la sesión o abre la primera pestaña), `set_window_title(title)
-> bool` (resuelve el `Window` bajo el Mutex y lo suelta antes de tocar CEF) y `quit()` (salir
del bucle de mensajes). `CefBackend` los implementa; `browser.rs` delega en `init`,
`activate_tab`, `finish_sleep`, `update_tab_title` y `close_all_browsers`; `client.rs::
on_window_destroyed` llama `quit()`. La sesión (`save_session`/`restore_session`/
`session_snapshot`) sigue como lógica del núcleo sobre `config`/estado y usa el ciclo de vida
de vistas del backend. `FakeBackend`/`Call` ampliados con `CreateMainWindow`/`SetWindowTitle`/
`Quit` y test de despacho. Validación Windows/Victus: `scripts\build.cmd test --release
--locked` **90 tests OK** (10 bin + 80 `jupiter-core`), `build --release --locked` sin warnings,
`git diff --check` limpio; smoke en vivo con ventana real (perfil temporal aislado): arranque,
`Ctrl+T` y `Alt+F4` con **0 procesos restantes** del árbol `jupiter-rs` (cierre limpio del
bucle). Refactor sin cambio de arquitectura ni de procesos persistentes; no hay medición nueva
de RAM/CPU/PSS.

## Cargas internas por `EngineBackend` (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #55 (`feat/engine-frame-nav-gabriel-windows`, commit de código `b931ecc`):
`client.rs::on_before_browse` resuelve el `tab_id` una sola vez con `tab_id_for_browser`
(consultando `browser_to_tab` bajo Mutex) y las acciones internas de paleta, nueva pestaña,
Ajustes y Escudos navegan con `engine::backend().navigate(id, &next)` en lugar de
`frame.load_url` directo; paleta mantiene `dispatch_palette_action(tab_id, action)`. Sin
cambios en la lógica de las páginas ni en el trait (reutiliza `navigate`). Validación
Windows/Victus: `scripts\build.cmd test --release --locked` **90 tests OK** (10 bin + 80
`jupiter-core`), `build --release --locked` sin warnings, `git diff --check` limpio; smoke en
vivo con ventana real y perfil temporal: abrir `https://jupiter.invalid/shields?site=example.com`
desde la barra carga `Escudos - Jupiter Rust` y `Alt+F4` deja 0 procesos restantes. Refactor sin
cambio de arquitectura ni de procesos persistentes; no hay medición nueva de RAM/CPU/PSS.

## Nueva pestaña y `data:` más rápidos (Windows/Victus, 2026-12-21)

PR #56 (`perf/newtab-url-cache-gabriel-windows`, commit de código `b08c29c`):
`AppState::newtab_url` cachea `(clave, url)` con `newtab_cache_key` puro
(`search_engine|page_theme|accent`), de modo que `state::new_tab_url()` no regenera ni
percent-codifica el HTML de inicio en cada pestaña y se recalcula sola al cambiar la config;
`html::data_url` usa tabla hexadecimal y reserva 3× en vez de `format!` por byte; `client.rs`
cierra las acciones de inicio con `new_tab_url()`; `newtab::page_url` sin uso se sustituye por
`page_url_for(&Config)`. Nuevo test puro `newtab_cache_key_tracks_render_inputs`.

Microbenchmark release en Victus (20 iteraciones, `Config::default()`, HTML de inicio de
**30 348 B**): `render_page` **0,013 ms**, `data_url` antiguo **0,907 ms** → nuevo **0,061 ms**
(~15× menos tiempo y sin realocaciones por byte; la caché evita además repetir render+codificación
en cada pestaña nueva).

Arranque real (ventana 1280×860 @125 %, `LOCALAPPDATA` temporal nuevo por repetición, sin
sesión guardada, medido desde `Start-Process` hasta título `Jupiter Rust`, polling 20 ms):

| Estado (2026-12-21, mismo equipo) | Rep 1 | Rep 2 | Rep 3 | Mediana |
|---|---:|---:|---:|---:|
| Antes (`master` `8a7522b`) | 2150 ms | 1313 ms | 1408 ms | 1408 ms |
| Después (`b08c29c`) | 1030 ms | 591 ms | 635 ms | 635 ms |

La bajada de arranque está condicionada por la caché de disco/OS entre corridas (la mejora
atribuible directamente al código es el microbench de `data_url` y la caché de URL, ~0,9 ms por
pestaña nueva); no presentarla como una mejora pura de ~2×. Reposo 10 s tras 15 s de espera
(nueva pestaña, 5 procesos, perfil temporal): antes 316 MiB WS / 201 privada / 0,33 % total
(0,04 núcleo); después **312 MiB WS / 203 privada / 0,22 % total (0,03 núcleo)** (dentro de la
variación). Validación: `scripts\build.cmd test --release --locked` **91 tests OK** (11 bin +
80 `jupiter-core`), `build --release --locked` sin warnings, `git diff --check` limpio.

## Clima opcional en el inicio (Windows/Victus, 2026-12-21, opt-in sin coste por defecto)

PR #57 (`feat/clima-opcional-inicio-gabriel-windows`, commit de código `dd3731f`):
`Config` suma `weather_enabled: bool` (false por defecto) y `weather_place: String` con
`clean_place` puro (sin controles, espacios colapsados, máx. 64 caracteres) y parse/format
probados; Ajustes añade la tarjeta **Clima** (toggle y formulario GET de ciudad, valor
escapado); `newtab.rs` añade el widget `Clima` (temperatura, estado WMO, máx/mín, ciudad) y
un `WEATHER_SCRIPT` separado con `fetch` a geocoding + forecast de Open-Meteo, solo cuando
`weather_enabled`; con el clima desactivado el HTML no incluye widget ni URLs de red (lo
verifica un test). La clave de caché de `new_tab_url` incluye `weather_enabled` y
`weather_place`. Tests nuevos de config/settings/newtab/clave: **94 tests OK** (11 bin + 83
`jupiter-core`), `build --release --locked` sin warnings y `git diff --check` limpio. Smoke en
vivo Windows/Victus con ventana real y perfil temporal: activar clima + ciudad `Madrid` desde
Ajustes (URL interna), nueva pestaña muestra **7° · Parcialmente nublado · máx 8° · mín 5° ·
Madrid · España** (API real: 6,8 °C, código WMO 2); captura
`docs/capturas/despues-clima-inicio-windows.png`. Sin coste en reposo por defecto: desactivado
no hay widget, script de clima ni peticiones; solo hace red cuando el usuario lo activa y abre
el inicio. No se midió RAM/CPU adicional con el clima activado (dos `fetch` puntuales a
Open-Meteo al cargar la página).

## Icono, manifest `SegmentHeap` y modo GUI (Windows/Victus, 2026-12-21)

PR #58 (`feat/build-windows-icono-segmentheap-gabriel-windows`, commit de código `3776a31`),
inspirado en cómo empaqueta ytm-rs (Aeri) su binario Windows (ver `docs/REFERENCIA-YTM-RS.md`):

- `build.rs` con `winresource 0.1.34` (solo build-dependency Windows, MIT/Apache-2.0): incrusta
  `assets/icon.ico` (16–256; planeta 3D con bandas y anillo diseñado en `assets/icon.sculta`
  con Sculta y empaquetado con `scripts/make-icon.ps1`), `ProductName`/`FileDescription` =
  `Jupiter Rust` (FileVersion 0.1.0) y un manifest con **`SegmentHeap`**, que aplica también a
  los procesos hijo de CEF (mismo ejecutable).
- `src/main.rs`: `windows_subsystem = "windows"` en release; verificado en la cabecera PE
  **subsystem = 2 (GUI)** (sin consola; no hay `println!`/`eprintln!` en el código).
- Verificado con `[System.Diagnostics.FileVersionInfo]` y `Icon::ExtractAssociatedIcon` que el
  exe expone el icono y metadatos nuevos; `test --release --locked` **94 tests OK** (11 bin + 83
  `jupiter-core`, sin cambio de conteo), `build --release --locked` sin warnings y
  `git diff --check` limpio. `Cargo.lock` añade `winresource 0.1.34` y sus dependencias de build.

Medición del `SegmentHeap` (Windows/Victus, release, ventana 1280×860 @125 %, `LOCALAPPDATA`
temporal nuevo, `JUPITER_OPEN_TABS` con 3 webs de fondo —Wikipedia Portada, GitHub, Hacker
News— además de la nueva pestaña activa; 15 s de espera y ventana de 10 s; 2 repeticiones):

| Estado | Procesos | Working set | Privada | CPU (% total 12 hilos) |
|---|---:|---:|---:|---:|
| Antes (sin SegmentHeap) | 8 | 698 / 714 MiB (media 706) | 429 / 460 MiB (media 444,5) | 0,08 / 0,27 % |
| Después (`3776a31`) | 8 | 682 / 679 MiB (media 680,5) | 415 / 416 MiB (media 415,5) | 0,25 / 0,07 % |

→ **−25,5 MiB WS (−3,6 %)** y **−29 MiB privada (−6,5 %)** de media, mismo número de procesos y
CPU en el mismo orden. Salvedad: el contenido exacto servido por las webs varía entre corridas
(no se controla con un fixture local); la dirección de la mejora es consistente en ambas
repeticiones y coincide con el comportamiento esperado de `SegmentHeap` al devolver memoria
tras picos de imágenes/JSON. No se midió regresión en reposo (el manifest no añade procesos ni
trabajo en segundo plano).

## Logo visible en ventana y barra (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #59 (`feat/logo-visible-gabriel-windows`, código `2791349`): el logo 3D de Júpiter se pinta
dentro de la app además de en el exe. `scripts/make-icon.ps1` escribe `assets/icon-32.rgba` y
`assets/icon-64.rgba`; `icons.rs` los incrusta y añade `premultiply_rgba` puro (test
`logo_bitmap_has_rgba_and_transparent_corners`; sustituye al orbe 2D procedural);
`native_ui.rs` usa el logo en el botón de nueva pestaña (32×32) y en
`Window::set_window_icon` (32/64 px); `win_chrome.rs` llama a `WM_SETICON` con
`ExtractIconExW` sobre el propio exe para titlebar/alt-tab/taskbar (CEF Views ponía el icono
azul genérico). Validación: `scripts\build.cmd test --release --locked` **94 tests OK** (11 bin
+ 83 `jupiter-core`), `build --release --locked` sin warnings, `git diff --check` limpio;
captura real en Windows/Victus (`docs/capturas/despues-logo-visible-windows.png`) confirmando
el logo en la barra de título, el botón de nueva pestaña y la barra de tareas. Sin cambios en
procesos, RAM ni CPU (solo bitmaps pequeños embebidos).

## Perfil aislado y modo portable (Windows/Victus, 2026-12-21)

PR #60 (`feat/perfil-portable-gabriel-windows`, commit de código `4de0b9c`):
`config::data_dir()` se resuelve una vez por proceso (`OnceLock`) con `resolve_data_dir` puro
(probado para portable, LOCALAPPDATA, XDG, HOME y temp): si existe `portable.txt` junto al
ejecutable usa `<exe>/data`; si no, `%LOCALAPPDATA%\JupiterRust` (Windows) o XDG/HOME (Unix) o
temp. `main.rs` fija el perfil CEF en `<datos>/cef` (`root_cache_path`) con
`cache_path = <datos>/cef/cache` y `persist_session_cookies = 1`, separándolo del
`CEF\User Data` global de Windows y persistiendo cookies de sesión entre reinicios.

Validación Windows/Victus: `scripts\build.cmd test --release --locked` **95 tests OK** (11 bin
+ 84 `jupiter-core`; +1 test puro `data_dir_resolves_portable_and_platform_locations`),
`build --release --locked` sin warnings, `git diff --check` limpio. Smoke real con
`LOCALAPPDATA` temporal:
- Perfil normal: se crean `JupiterRust\cef\...` y `JupiterRust\config.txt`; el
  `--user-data-dir` de todos los procesos CEF apunta a ese `JupiterRust\cef` temporal (ya no
  al `CEF\User Data` real); cierre limpio (0 procesos).
- Modo portable (`portable-test\portable.txt` junto al exe): aparecen `data\config.txt` y
  `data\cef\...` junto al ejecutable, `--user-data-dir` apunta ahí y no se crea
  `JupiterRust` en `LOCALAPPDATA`; cierre limpio (0 procesos).
- Nota: lanzar una segunda instancia mientras la primera sigue abierta con el mismo perfil
  deja procesos extra sin ventana nueva (CEF usa singleton lock por `root_cache_path`); se
  resolverá con el bloque de instancia única/deep links. No se midió cambio de RAM/CPU en
  reposo (el perfil solo cambia de ubicación).

## Instancia única y URLs por línea de comandos (Windows/Victus, 2026-12-21)

PR #61 (`feat/instancia-unica-urls-gabriel-windows`, commit de código `b0565a9`):
`src/single_instance.rs` deriva un named pipe por perfil (`fnv1a` de `config::data_dir()`
normalizado), de modo que portable e instalado conviven. `main` recoge URLs de `argv` (ignora
flags `-...`), si hay instancia viva le envía las líneas + `__SHOW__` y sale antes de
inicializar CEF. La instancia viva escucha en un hilo con
`CreateNamedPipeW`/`ConnectNamedPipe`/`ReadFile` (trata `ERROR_PIPE_CONNECTED`), encola en
`PENDING` y postea `FlushPending` al hilo UI; `flush_pending` (también en `on_window_created`)
abre las URLs con `normalize_input`/`open_tab` y llama a `focus_window()` (`show`+`activate`).
En no-Windows el forwarding es no-op y las URLs de `argv` se abren igual (pendiente socket
Unix).

Validación Windows/Victus: `scripts\build.cmd test --release --locked` **96 tests OK** (12 bin
+ 84 `jupiter-core`; +1 test de helpers `single_instance_helpers_are_stable`),
`build --release --locked` sin warnings, `git diff --check` limpio. Smoke real con copia
portable y `LOCALAPPDATA` temporal:
- 1.ª instancia (`jupiter-rs.exe`): 6 procesos, 1 ventana `Nueva pestaña - Jupiter Rust`.
- 2.ª instancia (`jupiter-rs.exe https://jupiter.invalid/shields?site=example.com`): el
  proceso sale solo; no aparecen procesos extra (7 en total por el renderer de la pestaña
  nueva, 1 ventana) y la 1.ª abre la pestaña activa `Escudos - Jupiter Rust`.
- 3.ª instancia sin argumentos: sale y deja la ventana de la 1.ª al frente.
- Cierre de la 1.ª con `CloseMainWindow`: 0 procesos restantes.
Antes de este PR, una 2.ª instancia con el mismo perfil dejaba 8 procesos con 1 ventana
(CEF singleton lock) sin abrir la URL; ahora se resuelve con el pipe. Sin procesos
persistentes nuevos: el hilo servidor vive dentro del proceso browser y muere con él.

## Ventana redimensionable y minimizable (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #62 (`fix/ventana-redimensionable-gabriel-windows`, commit de código `0af8d90`):
`MainWindowDelegate` implementa `can_resize`, `can_maximize` y `can_minimize` devolviendo 1.
En cef-rs 158 esos callbacks de `ImplWindowDelegate` tienen `Default::default()` = 0, así que
la ventana nacía con `style=0x16C80000` (`WS_CAPTION|WS_SYSMENU`, sin `WS_THICKFRAME`,
`WS_MINIMIZEBOX` ni `WS_MAXIMIZEBOX`) y el marco solo mostraba cerrar. Validación
Windows/Victus: `scripts\build.cmd test --release --locked` **96 tests OK** (12 bin + 84
`jupiter-core`; sin cambio de conteo), `build --release --locked` sin warnings, `git diff
--check` limpio; en vivo `GetWindowLong` devuelve `0x16CF0000` con los tres bits activos,
`ShowWindow` minimizar/maximizar/restaurar funciona (`IsIconic`/`IsZoomed` true/false) y la
barra de título muestra — □ ✕ (captura `docs/capturas/despues-ventana-botones-windows.png`).
Fallo cef-rs #21 añadido al README. Sin impacto en procesos, RAM ni CPU.

## Tema personalizado `theme.conf` (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #63 (`feat/theme-conf-gabriel-windows`, commit de código `7465a42`), inspirado en el
`theme.conf` de ytm-rs: `crates/jupiter-core/src/page_theme.rs` suma `ThemeOverride`,
`parse_theme_override` (`accent`, `accent_2`, `accent_text`, `bg` en `#RRGGBB`; ignora
claves/valores inválidos), `theme_css_for(&Config)` (tokens efectivos), `ui_accent(&Config)`
(color de la barra nativa) y deriva `accent_2` (35 % blanco) y `accent_text` (65 % blanco)
cuando solo se define `accent`; si se define `bg`, los glows usan los acentos efectivos.
`config::load` lee `theme.conf` de la carpeta de datos (no se escribe en `config.txt` ni
afecta a la caché de `new_tab_url` salvo por los campos de config ya existentes);
`page_start_config` aplica el tema efectivo; `native_ui` usa `ui_accent` en pestaña activa,
sugerencias, estrella de marcador y botón/texto de Escudos; Ajustes muestra la nota "Tema
personalizado" cuando hay override. Tests nuevos: `theme_conf_overrides_colors_and_derives_tints`
y `page_shows_theme_conf_note_when_override_active`.

Validación Windows/Victus: `scripts\build.cmd test --release --locked` **98 tests OK** (12 bin
+ 86 `jupiter-core`; +2), `build --release --locked` sin warnings, `git diff --check` limpio.
Smoke visual con perfil temporal y `theme.conf` (`accent=#ff7a1a`, `bg=#140d0a`): la barra
(pestaña activa, chip RUST · CEF VIEWS, Escudos) y el inicio muestran el acento naranja
cálido y el fondo cálido en lugar del violeta/aurora por defecto. Sin cambios en procesos, RAM
ni CPU (solo cálculo de tokens al renderizar las páginas internas y la barra).

## Clic en pestaña/× sin crash y título de ventana fijo (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #64 (`fix/click-pestana-cierra-navegador-gabriel-windows`, commit de código `08809cb`):
- **Crash al pulsar pestaña o ×**: `ActionButton::on_button_pressed` ejecutaba `on_action`
  dentro del propio callback del botón. Activar o cerrar pestaña reconstruye/elimina los botones
  de la barra (incluido el pulsado) y destruir un `LabelButton` de CEF Views a mitad de su
  evento de clic tumbaba el proceso (en la reproducción con pulsos directos al HWND el build
  previo cerraba el proceso browser con `crashpad not connected`). Ahora la acción se encola
  con `post_task(ThreadId::UI, DeferredAction)` y se ejecuta en el siguiente ciclo del hilo UI.
  Documentado como fallo CEF Views #22 en el README.
- **Título duplicado**: el título de la ventana mostraba `«título de la pestaña — Jupiter Rust»`
  y la pestaña justo debajo repetía el mismo título («Nueva pestaña» dos veces). Ahora la
  ventana usa siempre `Jupiter Rust` (`window_title_for` retirado; lo fija `on_window_created`;
  `update_tab_title` ya no toca la ventana).

Validación: `scripts\build.cmd test --release --locked` **98 tests OK** (12 bin + 86
`jupiter-core`; sin cambio de conteo), `build --release --locked` sin warnings, `git diff
--check` limpio. Smoke con pulsos `SendMessage` directos al HWND (sin mover ratón ni teclado
del escritorio): título `Jupiter Rust` estable y proceso vivo tras clics en títulos y × de
pestañas (con 2 pestañas y con la última); en el build anterior, el mismo pulso en la zona de
pestañas terminaba el proceso. Sin impacto en procesos, RAM ni CPU.

## Barra de título sin texto (Windows/Victus, 2026-12-21, sin cambio de rendimiento)

PR #65 (`fix/barra-titulo-sin-texto-gabriel-windows`): `client.rs::on_window_created` fija
`set_window_title("")`. La barra de título nativa de Windows queda solo con el logo a la
izquierda y — □ ✕ a la derecha; ni «Jupiter Rust» ni el título de la pestaña se repiten arriba
(el título vive en la pestaña y la taskbar/alt-tab usan icono y `ProductName` del exe).
Validación: `scripts\build.cmd test --release --locked` **98 tests OK** (12 bin + 86
`jupiter-core`; sin cambio de conteo), `build --release --locked` sin warnings, `git diff
--check` limpio; `GetWindowText` del HWND devuelve cadena vacía y captura
`docs/capturas/despues-barra-sin-titulo-windows.png`. Sin impacto en procesos, RAM ni CPU.

## Reabrir pestaña cerrada con Ctrl+Mayús+T (2026-12-21, sin cambio de rendimiento)

PR #67 (`feat/reabrir-pestana-cerrada-gabriel-windows`, commit de código `aeaa61f`):
`Command::ReopenClosedTab` en `crates/jupiter-core/src/shortcuts.rs` (Ctrl+Mayús+T; Ctrl+Mayús+W
sigue sin manejarse) con test `reopen_closed_tab_shortcut`; `AppState::closed_tabs` guarda hasta
16 `ClosedTab { url, keep_awake }` con `push_closed_tab` puro (ignora URL vacía/`about:blank`) y
test `closed_tab_stack_skips_empty_and_caps_size`; `close_tab` apila la pestaña web cerrada
antes de soltarla y `browser::reopen_closed_tab()` saca la última y la reabre activa
restaurando `keep_awake`; `src/shortcuts.rs` despacha la orden. Las páginas internas (`data:`)
no se apilan porque no tienen URL propia. Validación: `scripts\build.cmd test --release
--locked` **100 tests OK** (13 bin + 87 `jupiter-core`; +2), `build --release --locked` sin
warnings, `git diff --check` limpio; smoke de arranque con el binario final. Sin procesos,
RAM ni CPU añadidos (solo una pila en memoria acotada a 16 entradas).

## Empaquetado portable e instalador Windows (Windows/Victus, 2026-12-21)

PR #68 (`feat/empaquetado-portable-instalador-gabriel-windows`, commit de código `6624def`):
`scripts/package-windows.ps1` arma el paquete con el runtime CEF (lista blanca: `jupiter-rs.exe`,
`libcef.dll`, `chrome_elf.dll`, paks, `d3dcompiler_47.dll`, `dxcompiler.dll`, `icudtl.dat`,
`v8_context_snapshot.bin`, swiftshader/vulkan, `locales/` y `CREDITS.html`) + `README.md` +
`icon.ico`:

- `dist\JupiterRust-0.1.0-portable.zip`: **188,2 MB comprimido / 428,5 MB descomprimido**
  (`libcef.dll` son 288,5 MB en disco). Incluye `portable.txt` para que los datos (`config.txt`,
  sesión, `cef/`, etc.) queden en `data\` junto al ejecutable.
- `dist\payload\` + `installer\jupiter-rs.iss`: instalador Inno Setup 6 por usuario (sin UAC por
  defecto), LZMA2/ultra, accesos directos y desinstalador. `scripts\package-windows.ps1
  -Installer` detecta `ISCC.exe` y compila `dist\JupiterRust-setup-0.1.0.exe`; en esta PC no
  está Inno Setup (aviso claro y se genera solo el portable).
- `/dist` añadido a `.gitignore`.

Validación Windows/Victus: `scripts\build.cmd test --release --locked` **100 tests OK** (13 bin
+ 87 `jupiter-core`; sin cambios de Rust), `build --release --locked` sin warnings y `git diff
--check` limpio. Portable validado extrayendo el zip en una carpeta temporal con
`LOCALAPPDATA` aislado: arranca con ventana viva y título vacío, crea `data\config.txt` y
`data\cef\` junto al exe, no crea `JupiterRust` en `LOCALAPPDATA` y cierra con 0 procesos.
Sin cambios de procesos/RAM/CPU en ejecución; el zip pesa ~188 MB por el runtime CEF oficial.

## Página de Actualizaciones y smoke CDP (Windows/Victus, 2026-12-21)

PR #69 (`feat/actualizaciones-github-gabriel-windows`): página interna **Actualizaciones**
(`crates/jupiter-core/src/update.rs` + fachada `src/update.rs`, acción `Action::Updates` en la
paleta, enlace en el pie de Ajustes, intercepción de `https://jupiter.invalid/update` en
`on_before_browse`). Muestra la versión del binario y consulta
`https://api.github.com/repos/gabrielmolletones19-star/jupiter-rs/releases/latest` con `fetch`
al abrirse o al pulsar **Volver a comprobar**; si hay versión nueva muestra notas, tamaño,
digest SHA-256 (si el asset lo trae) y enlace al instalador o portable, y solo acepta URLs
`https://github.com/` o `https://api.github.com/`. Sin cambios en procesos/RAM/CPU en reposo
(solo una pestaña más si se abre).

Validación Windows/Victus:

- `scripts\build.cmd test --release --locked`: **103 tests OK** (13 bin + 90 `jupiter-core`; +3),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- JS de la página: `node` valida sintaxis y 12 casos de comparación semver/pre-releases y
  selección de asset (`JupiterRust-setup-*.exe` > `-portable.zip` > `.exe` > `.zip`; rechaza
  URLs que no sean GitHub https).
- Smoke en vivo sin tocar el escritorio (`JUPITER_CDP_PORT=9333` + perfil temporal, URL
  `https://jupiter.invalid/update` por `argv`): con `LOCALAPPDATA` limpio la pestaña carga con
  título `Actualizaciones`, `innerWidth 1266` CSS a `dpr 1.25` y el fetch real a GitHub
  devuelve 404 → **«Todavía no hay releases publicadas»** con enlace a releases; con `fetch`
  mockeado por CDP a un release `v0.2.0` la página muestra **«Nueva versión disponible:
  Jupiter Rust 0.2.0»**, `Descargar JupiterRust-setup-0.2.0.exe (187,9 MB)`, enlace
  `https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/...` y
  `SHA-256: abc123 · verifica con certutil -hashfile archivo SHA256`.
- Captura `docs/capturas/despues-actualizaciones-windows.png` con `scripts\shot-window.ps1`

## Importar marcadores HTML (Windows/Victus, 2026-12-21)

PR #71 (`feat/importar-marcadores-html-gabriel-windows`): botón «Importar HTML» en la página
de marcadores + diálogo nativo (`BrowserHost::run_file_dialog`) y parser/fusión puros en
`crates/jupiter-core/src/bookmarks.rs`. Sin procesos/RAM/CPU extra en reposo.

- `scripts\build.cmd test --release --locked`: **107 tests OK** (13 bin + 94 `jupiter-core`; +4),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- Tests nuevos: `parse_netscape_html` con export tipo Chrome/Edge/Firefox (comillas dobles,
  simples y sin comillas, mayúsculas/minúsculas, `&amp;`/`&iacute;`/`&#38;`/`&#x1F600;`, tags dentro
  del título, `javascript:` descartado, duplicados), `merge_imported` (duplicados, entidades de
  control, tope 1000), `is_import_action` y render con botón/aviso escapado.
- Smoke CDP con perfil temporal (`LOCALAPPDATA` aislado): la página de Marcadores muestra
  `Importar HTML` apuntando a `https://jupiter.invalid/bookmarks/import`; al pulsarlo por CDP
  se abre el diálogo nativo `#32770` con título «Importar marcadores HTML (Chrome, Edge,
  Firefox)» y filtros HTML; al cerrarlo con `WM_CLOSE` el callback de CEF se invoca con lista
  vacía y la app sigue viva en la página de Marcadores. Automatizar la selección del archivo
  por mensajes al HWND del diálogo moderno de Windows no funcionó (SetText + BM_CLICK/IDOK/VK_RETURN
  cierran el diálogo con lista vacía), así que la selección se prueba por la lógica pura y la
  apertura/cierre del diálogo en vivo.
- Captura `docs/capturas/despues-marcadores-importar-windows.png` (PrintWindow PerMonitorV2).
- Nota: falta importar contraseñas CSV + gestor local cifrado y perfiles con UI (siguientes
  PRs del bloque B de §2.3).

## Bóveda local de contraseñas cifrada + importar CSV (Windows/Victus, 2026-12-21)

PR #72 (`feat/gestor-contrasenas-local-gabriel-windows`): `crates/jupiter-core/src/passwords.rs`
+ fachada `src/passwords.rs`; `ring` pasa a dependencia directa de `jupiter-core` (ya estaba en
el árbol por `rustls`, `Cargo.lock` +1 línea). Sin procesos/RAM/CPU extra en reposo (una página
interna más si se abre).

- `scripts\build.cmd test --release --locked`: **115 tests OK** (13 bin + 102 `jupiter-core`; +8),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- Cripto/CSV/tests: roundtrip PBKDF2-HMAC-SHA256 (10 000 iteraciones en test) + AES-256-GCM,
  master incorrecta, ciphertext manipulado, cabecera corta, iteraciones bajas rechazadas;
  serialización con acentos/controles; `normalize_site`; CSV Chrome con BOM/CRLF/comillas
  dobladas/comas y saltos dentro de comillas + Firefox; fusión sin duplicados y tope; query
  actions; render por estados con escapado y `is_import_action`.
- Smoke CDP real con perfil temporal (`passwords-localappdata`, `LOCALAPPDATA` aislado):
  1) página inicial → formulario «Crear bóveda»; 2) crear con master `MaestraSegura123` →
     «Bóveda creada y desbloqueada»; 3) añadir `https://www.Example.com/login`, `ana@example.com`,
     `s3cr3t!<&`, nota → guardada como `example.com` y listada con la contraseña exacta;
  4) **Bloquear** → estado bloqueado; 5) desbloquear con `MalaMaster123` → «No se pudo
     desbloquear: contraseña maestra incorrecta o bóveda dañada»; 6) desbloquear con la master
     correcta → entrada persistida; 7) reiniciar el proceso → arranca bloqueada y al desbloquear
     la entrada sigue ahí; 8) `vault.bin` de **125 bytes** empieza por `JUPV1` y no contiene
     `example`, `ana@`, `s3cr3t` ni `Maestra` en claro; 9) botón «Importar CSV» abre el diálogo
     nativo «Importar contraseñas CSV (Chrome, Edge, Firefox)» y `WM_CLOSE` lo cierra dejando la
     app viva.
- Captura `docs/capturas/despues-contrasenas-windows.png` (página desbloqueada con una entrada).
- Límites conocidos: la contraseña maestra y las contraseñas viajan por la query interna
  `https://jupiter.invalid/passwords?...` (no sale a la red y la URL se intercepta antes de
  navegar, pero queda como limitación de las páginas `data:` sin IPC); el importado CSV deja el
  archivo original en disco (la página avisa de borrarlo); no hay autollenado en webs ni perfiles
  todavía; la automatización de selección de archivo en el diálogo moderno de Windows no se pudo
  hacer por mensajes al HWND (la lógica CSV está cubierta por tests puros).

## Perfiles múltiples (Windows/Victus, 2026-12-21)

PR #73 (`feat/perfiles-multiples-gabriel-windows`): `profiles.rs` + fachada CEF, página
`Perfiles`, `profiles.txt` en la carpeta base, cambio de perfil con relanzamiento. Sin procesos
extra en reposo (una página interna más si se abre); cada perfil abierto suma su propio árbol CEF.

- `scripts\build.cmd test --release --locked`: **121 tests OK** (13 bin + 108 `jupiter-core`; +6),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- Tests nuevos: parseo/formato de `profiles.txt` y valores por defecto; `slugify`/`valid_id`/CRUD
  de perfiles y restricciones (no Principal, no activo, nombres duplicados); `apply_query`;
  `profile_dir`/`data_dir_for` seguros; render con escapado y botones; `html::percent_decode`/
  `parse_query`.
- Smoke CDP real con perfil temporal (`profiles-localappdata`, `LOCALAPPDATA` aislado):
  - inicial: 1 perfil (Principal activo, sin Usar ni Eliminar);
  - crear «Trabajo» → `profiles.txt` con `active=default` y `trabajo\tTrabajo`, aviso y botones
    Usar/Renombrar/Eliminar;
  - `?switch=trabajo` → se guarda `active=trabajo`, se lanza un proceso nuevo y se cierra la
    ventana anterior (pid distinto): aparece `JupiterRust\profiles\trabajo\` con `config.txt`,
    `session.txt`, `lists-v2.txt` y `cef\` propios; la carpeta base conserva los suyos;
  - relanzando con CDP sobre el perfil activo: la página muestra «Trabajo» activo y «Principal»
    sin Eliminar; `?switch=default` vuelve a Principal con otro proceso y `profiles/trabajo`
    conserva sus datos; renombrar a «Trabajo 2026» mantiene el id `trabajo`; eliminar borra
    `profiles/trabajo` y deja `profiles.txt` con solo Principal;
  - nota: el proceso relanzado hereda `JUPITER_CDP_PORT` y puede no reabrir CDP si el puerto aún
    estaba ocupado por el proceso saliente; no afecta al uso normal.
- `scripts/shot-window.ps1` mejora: elige la ventana visible más grande del proceso con
  `EnumWindows` (el `MainWindowHandle` de .NET devolvía a veces una ventana auxiliar de 199×34).
- Captura `docs/capturas/despues-perfiles-windows.png`.

## Autollenado y guardado de contraseñas en webs (Windows/Victus, 2026-12-21)

PR #74 (`feat/autollenado-contrasenas-gabriel-windows`): al terminar la carga (`on_load_end`) de
una página web con la bóveda desbloqueada se inyecta un ayudante con **solo** las credenciales
del host/subdominio; rellena el login y captura el envío por el canal de consola
`__JUPITER_PW_SAVE__`. Sin procesos/RAM extra en reposo; un script pequeño por página web
mientras la bóveda esté desbloqueada.

- `scripts\build.cmd test --release --locked`: **123 tests OK** (13 bin + 110 `jupiter-core`; +2),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- Tests nuevos: `filter_credentials_for_url`/`site_matches` (mismo host, subdominio,
  `evil-example.com`/`example.com.evil.org` rechazados, `data:` vacío) y
  `build_login_helper_script`/`login_helper_script` (escape de `</script>`, comillas y `&`,
  prefijo literal, opt-in bloqueado); más `classify_console_message` con
  `__JUPITER_PW_SAVE__ana%40example.com|p%26%3C%7C%20%20` en los tests del binario.
- Smoke real con servidor HTTP local (`127.0.0.1:8123`, página `/login` con
  `input[type=email]` + `input[type=password]`) y CDP (perfil temporal, `LOCALAPPDATA` aislado):
  1) crear bóveda y añadir `127.0.0.1` / `ana@example.com` / `claveVieja`;
  2) navegar a `http://127.0.0.1:8123/login` → ambos campos rellenos solos
     (`ana@example.com`, `claveVieja`);
  3) cambiar la contraseña a `claveNueva&<` y enviar el formulario → el form navega a
     `/login?email=ana%40example.com&password=claveNueva%26%3C` y el título pasa a «Login enviado»;
  4) volver a `https://jupiter.invalid/passwords` → **1 sola entrada** (`127.0.0.1`,
     `ana@example.com`) con la contraseña actualizada a `claveNueva&<` (sin duplicar).
- Bug corregido durante el smoke: el script usaba `compareDocumentPosition(pw) & 2` (PRECEDING)
  para detectar el input de usuario; es `& 4` (FOLLOWING), con lo que ahora rellena usuario y
  contraseña.
- Límites conocidos: el guardado es silencioso al enviar (sin diálogo de confirmación) y solo
  ocurre con la bóveda desbloqueada; formularios que no disparan `submit` (login 100 % JS) no se
  capturan; la página puede leer lo que se autollenó (mismo riesgo que teclearlo); las
  credenciales de otros sitios nunca se inyectan (el filtrado por host/subdominio se hace en
  Rust).

## Aplicador nativo de actualizaciones + script de release (Windows/Victus, 2026-12-21)

PR #75 (`feat/aplicador-actualizaciones-gabriel-windows`): `serde_json` pasa a dependencia
directa de `jupiter-core` (ya estaba en el árbol, `Cargo.lock` +1 línea). Sin procesos/RAM extra
en reposo; durante una actualización solo existe un hilo/descarga temporal y el helper
`--apply-update` (proceso corto que espera al pid y lanza el instalador).

- `scripts\build.cmd test --release --locked`: **128 tests OK** (13 bin + 115 `jupiter-core`; +5),
  `build --release --locked` sin warnings y `git diff --check` limpio.
- Tests nuevos: `parse_release` con JSON de GitHub (tag, assets, digest inválido descartado) y
  `is_newer_version` (pre-releases, `0.10.0 > 0.9.9`, basura); `is_trusted_asset_url` /
  `preferred_asset` (instalador > portable, rechazo de http/otro repo/`..`/evil, loopback solo
  en dev) y `safe_asset_name`; vectores conocidos de SHA-256 (`abc`, vacío) y `verify_digest`
  (mayúsculas, formato); `parse_update_args` (`--apply-update <ruta>`, `--apply-update=`,
  `--after=<pid>`, `--after <pid>`, casos sin ruta); páginas de progreso/resultado con spinner,
  aviso escapado y enlace a Actualizaciones.
- Smoke con servidor HTTP local (`127.0.0.1:8124`) y `JUPITER_UPDATE_API` (perfil temporal,
  `LOCALAPPDATA` aislado, CDP en la pestaña de Contraseñas que navega a
  `https://jupiter.invalid/update/install`):
  - **caso bueno** (`/api/good`: release `v9.9.9` con `JupiterRust-setup-9.9.9.cmd` de 114 B y
    digest SHA-256 real): se descarga en `JupiterRust\updates\JupiterRust-setup-9.9.9.cmd`,
    el hash calculado coincide (`ed55359c…`), la app lanza
    `jupiter-rs.exe --apply-update <ruta> --after=<pid>`, la ventana se cierra, el helper
    espera a que termine el proceso y ejecuta el `.cmd` (`cmd /C`) → marcador «instalado por
    updater» creado y `updates/apply.log` con «lanzado»;
  - **caso digest malo** (`/api/bad`: digest `sha256:000…`): la página muestra «el SHA-256 del
    archivo descargado no coincide con el publicado; descarga cancelada», el archivo no queda en
    disco y la app sigue viva.
- `scripts\release-windows.ps1 -DryRun -SkipPackage -Tag v0.1.0 -Notes "Prueba seca"`: imprime el
  `gh release create v0.1.0 <portable.zip> --title "Jupiter Rust 0.1.0" --notes ...` y avisa de
  que no hay instalador `.exe` (ISCC no instalado). No se ha publicado ninguna release real.
- Límites conocidos: la descarga nativa solo acepta assets de
  `https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/...` (loopback con
  `JUPITER_UPDATE_API` para desarrollo); si el release no trae `digest`, se calcula y muestra el
  SHA-256 pero no se puede comparar (`digest_verified=false`); el instalador `.exe` se ejecuta con
  `/SILENT /NORESTART` y `CloseApplications=yes`; en `.zip` solo se descarga/verifica y se indica
  la ruta; falta firmar el código (SmartScreen) y probar el instalador Inno Setup compilado.
  `https://jupiter.invalid/passwords?...` (no sale a la red y la URL se intercepta antes de
  navegar, pero queda como limitación de las páginas `data:` sin IPC); el importado CSV deja el
  archivo original en disco (la página avisa de borrarlo); no hay autollenado en webs ni perfiles
  todavía; la automatización de selección de archivo en el diálogo moderno de Windows no se pudo
  hacer por mensajes al HWND (la lógica CSV está cubierta por tests puros).
  (PrintWindow sin robar foco). Nota de medición: `PrintWindow` desde PowerShell DPI-unaware
  recorta la ventana al 125 %; el script fija PerMonitorV2 antes de leer el rect (el manifest
  del exe ya declara `PerMonitorV2`, `SegmentHeap` y la ventana física real es 1600×1075 px al
  125 %).
