# Resultados en Linux — PoC WebKitGTK (experimental)

> **MEDICIONES REALES AÑADIDAS EL 2026-12-24** en Linux Mint 22.2 x86_64
> (Xvfb, OpenGL llvmpipe, WebKitGTK 2.52.6, GTK 3.24.41). La tabla siguiente se
> actualizó con las ejecuciones registradas al final. Las sondas JS de la fixture
> (códecs/EME/WebGL/cosméticos) se volcaron al log con `PROBES ...` y están reflejadas
> en la matriz funcional. **Reproducción real de YouTube verificada** con
> `--media-probe` + gesto real (`xdotool`): VP9 + Opus/E-AC-3, frames avanzando y 0
> perdidos; YouTube eligió 480p30–720p60 por ABR en Xvfb (no 1080p/4K). Quedan
> pendientes los atajos interactivos y las webs reales. **Optimización H.264 + VA-API**
> (`--force-h264`, 2026-12-24): en esta GPU Skylake no hay VA-API para VP9/AV1; forzando
> H.264 YouTube usa `vah264dec` y el PSS a 1080p60 baja de **1102,6 a 953,1 MiB** (−13,6 %).

## Cómo se rellena

Comando único recomendado en Linux (desde `experiments/webkitgtk-linux`):

```bash
chmod +x scripts/run-linux.sh scripts/measure.sh
./scripts/run-linux.sh --fixture --label "reposo fixture" --smoke 15 --seconds 10
./scripts/run-linux.sh --url "https://example.com/" --label "example.com" --smoke 20 --seconds 10
./scripts/run-linux.sh --url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" \
  --label "YouTube 1080p60" --smoke 25 --seconds 15 --settle 8
```

`run-linux.sh` compila con `cargo build --release --locked`, hace un smoke test con
`--temp-profile`, `--smoke N` (autocierre limpio) y `timeout` externo, llama a
`scripts/measure.sh` y **añade al final de este archivo** un bloque con fecha, entorno
y resultado. Si la compilación falla, también lo anota.

## Plantilla de resultado (resumen en tabla)

Rellenar esta tabla a mano tras revisar las ejecuciones (o pedírselo al agente con la
salida de `run-linux.sh`). Los valores son **pendientes** hasta que se ejecute en Linux.

### Entorno

- **Fecha:** _(pendiente)_
- **Equipo / CPU / GPU:** _(pendiente; esperado ThinkPad X270, Intel HD 520)_
- **Distro / kernel:** _(pendiente; esperado Linux Mint Xfce + X11)_
- **Versión de `webkit2gtk-4.1` (`pkg-config --modversion`):** _(pendiente)_
- **Versión de GTK3 / Rust / Cargo:** _(pendiente)_
- **Plugins GStreamer con códecs (`gst-inspect-1.0`):** _(pendiente)_
- **Modo de vídeo / aceleración:** _(pendiente: VA-API sí/no, `--hw-accel`, software)_

### Tabla de mediciones (solo tras ejecutar en Linux)

| Escenario | Fecha | Procesos | PSS (MiB) | RSS sumado (MiB) | Privada (MiB) | CPU (% 1 núcleo) | Arranque (ms) | Cierre (procesos vivos) | Resultado |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| Fixture interno en reposo | 2026-12-24 | 3 | 186,4 | 383,2 | 133,4 | 3,6 % | 1063 | 0 | ✅ Xvfb/llvmpipe |
| `example.com` en reposo | 2026-12-24 | 3 | 188,2 | 395,9 | 132,3 | 0,0 % | 1154 | 0 | ✅ carga `Example Domain` |
| YouTube (solo página cargada, sin reproducir) | 2026-12-24 | 4 | 789,9 | 1076,8 | 705,1 | 19,3 % | 9735 | 0 | ✅ título carga |
| YouTube reproduciendo (Big Buck Bunny 4K60, ABR 480p30, Xvfb/llvmpipe) | 2026-12-24 | 4 | 859,3 | 1151,9 | 773,8 | 94,4 % | 9292 | 0 | ✅ VP9+EC-3, 0 frames perdidos |
| YouTube 1080p60 VP9 (display real X11, perfil persistente) | 2026-12-24 | 4 | 1102,6 | 1439,8 | 999,9 | 165,7 % | 4208 | 0 | ✅ 1920×1080@60 VP9+EC-3, 1 frame perdido de 503 |
| YouTube 1080p60 H.264 VA-API (`--force-h264`, display real) | 2026-12-24 | 4 | 953,1 | 1291,9 | 849,5 | 159,1 % | 5284 | 0 | ✅ `avc1.64002A` (299)+EC-3, 0 perdidos de 537 |
| Vídeo local H.264 1080p60 (VA-API, sin YouTube) | 2026-12-24 | 3 | 197,2 | 387,6 | 136,4 | 31,7 % | 1190 | 0 | ✅ 0 perdidos de 212 |
| YouTube 4K60 real | _(pendiente)_ | — | — | — | — | — | — | — | ⚠️ no seleccionado en Xvfb; falta probar 4K real |
| Fixture con `--no-cosmetic` | _(pendiente)_ | — | — | — | — | — | — | — | — |

Referencia **de CEF** en la misma máquina (ya medida en `docs/BENCHMARK.md`, X270,
2026-12-18; **no es medición de WebKitGTK**): reposo nueva pestaña 8 procesos / 423 MiB
PSS / 0,7 % CPU de un núcleo; YouTube 1080p60 AV1 8 / 1058 MiB / 162,6 %; YouTube 4K60
VP9 8 / 1380 MiB / 276,1 %. La PoC WebKitGTK ya está medida en Xvfb (ver tabla y ejecuciones); pendiente reproducción de vídeo/GPU real.

### Matriz funcional a comprobar en Linux

| Prueba | Esperado / criterio | Resultado real | Notas |
|---|---|---|---|
| Fixture: `__JUPITER_WK_INIT__` | `sí (1)` | ✅ `sí (1)` | `PROBES` del 2026-12-24 |
| Fixture: `#AC_ad` y `#cookie-banner` | `display: none` con cosmético; visibles con `--no-cosmetic` | ✅ `none` / `none`, `st-style=presente` | falta probar `--no-cosmetic` |
| Fixture: `MediaSource` H.264 (avc1) | depende de plugins GStreamer (`gstreamer1.0-libav`) | ✅ sí · `avc1.640028` | GStreamer `avdec_h264` |
| Fixture: `MediaSource` AAC (mp4a) | depende de plugins GStreamer | ✅ sí · `mp4a.40.2` | GStreamer `avdec_aac` |
| Fixture: VP9 / AV1 / HEVC | anotar sí/no y plugin usado | ✅ VP9 sí (`vp09.00.51.08`) · AV1 sí (`av01.0.13M.08`) · HEVC sí (`hvc1.1.6.L93.B0`) | plugins `vp9dec`, `av1dec`, `vah265dec` |
| `mediaCapabilities` H.264 1080p60 | `supported`/`smooth`/`powerEfficient` | ✅ `supported=true smooth=true powerEfficient=true` | |
| `mediaCapabilities` AV1 4K60 | `supported`/`smooth`/`powerEfficient` | ✅ `supported=true smooth=true powerEfficient=false` | |
| EME Widevine / ClearKey | Widevine probable no; ClearKey probable sí | ❌ ambos: `EME no disponible` | `navigator.requestMediaKeySystemAccess` no existe en este WebKitGTK 2.52.6 de Ubuntu |
| WebGL / WebGL2 | renderer (VA-API/Mesa/llvmpipe) | ✅ `WebGL2 · Apple GPU` | render software llvmpipe (Mesa 25.2.8); falta GPU real |
| `example.com` | carga y título `Example Domain` | ✅ carga y título `Example Domain` | 3 proc / 188,2 MiB PSS |
| YouTube 1080p60 | vídeo+audio fluidos; códec real | ✅ **reproduce 1080p60 real en display X11**: VP9 (`vp09...303`) + E-AC-3, 1 perdido de 503; con `--force-h264` + VA-API (`avc1.64002A`) 0 perdidos de 537 | VP9: 4 proc / **1102,6 MiB PSS** / 165,7 % CPU; H.264 VA-API: 4 proc / **953,1 MiB PSS** / 159,1 % CPU |
| YouTube 4K60 | reproducción aceptable o limitación anotada | ⚠️ no seleccionado por ABR en Xvfb; el vídeo 4K60 se reprodujo a 480p30/720p60 VP9 | 4K real pendiente de probar en display real |
| Atajos F5/F11/F12/Alt+←/→/Ctrl+Q | funcionan | ⚠️ espacio (play/pause de YouTube) sí con `xdotool`; resto pendiente | falta prueba interactiva (Xvfb/xdotool) |
| Cierre limpio | 0 procesos huérfanos | ✅ 0 vivos en las 3 ejecuciones | |
| Webs reales (Wikipedia, GitHub, HN, X, WhatsApp Web, etc.) | anotar fallos/parches | _(pendiente)_ | |

### Qué mirar al probar (checklist)

- [x] **Fixture**: abre sin URL; todo cosmético oculto, sondas en verde o con motivo claro (2026-12-24).
- [x] **Códecs H.264/AAC**: `MediaSource.isTypeSupported` sí en H.264/AAC/VP9/AV1/HEVC; `gst-inspect-1.0` muestra `avdec_h264`, `avdec_aac`, `vp9dec`, `av1dec` (2026-12-24).
- [x] **YouTube 1080p60 y 4K60**: reproducción real verificada con `--media-probe`; YouTube ABR eligió 480p30–720p60 VP9 (no 1080p/4K) en Xvfb; 0 frames perdidos; audio Opus/E-AC-3 (sonido audible sin verificar en entorno sin servidor de audio).
- [ ] **RAM / CPU / procesos**: comparar con CEF en la misma sesión; PSS de `smaps_rollup` es la métrica principal.
- [ ] **Arranque**: `INICIO → LOAD_FINISHED` del log y `time` de pared con perfil nuevo.
- [x] **Cierre limpio**: tras `--smoke`/Ctrl+Q/cerrar ventana, 0 procesos de la app y de WebKit hijos (3 ejecuciones Xvfb).
- [ ] **Estabilidad**: sin caídas de `WebKitWebProcess`; probar pestaña/ventana, F11, F12 y `--fullscreen`.
- [x] **DRM**: Widevine y ClearKey fallan (`EME no disponible`: la API EME no existe en este build de WebKitGTK 2.52.6).

## Reproducción real de YouTube (2026-12-24, Xvfb/llvmpipe)

Método: `scripts/test-youtube-linux.py` lanza Xvfb aislado, abre
`https://www.youtube.com/watch?v=aqz-KE-bpKQ` (Big Buck Bunny 4K60) con
`--temp-profile --media-probe`, espera `LOAD_FINISHED`, hace clic en el centro del
vídeo con `xdotool` (gesto de usuario real) y, si hace falta, pulsa espacio; espera a
que `currentTime` avance y mide PSS/RSS/privada y CPU durante 8 s. `--media-probe`
vuelca cada 2 s el estado de `<video>` y `getStatsForNerds()` de YouTube (`MEDIA
sample=...` en el log).

Resultados de las ejecuciones con reproducción confirmada:

| Ejecución | Ventana | Resolución elegida por ABR | Códec vídeo / audio | Muestra | Frames | PSS / RSS / privada | CPU (% 1 núcleo) |
|---|---|---|---|---|---:|---|---:|---:|
| `wk-yt2` (sin medir RAM) | 1280×860 | 1280×720@60 | VP9 (`vp09.00.51.08`) / `ec-3` | `currentTime` 1,54→5,49 s; `state=1` | 330, **0 perdidos** | — | — |
| `wk-yt4` (sin medir RAM) | 1920×1080 (fullscreen) | 1280×720@30 | VP9 (`vp09.00.51.08`) / `opus` | `currentTime` 0,07→6,07 s; `state=1` | 183, **0 perdidos** | — | — |
| `yt-bbb2` (medida) | 1280×860 | 854×480@30 | VP9 (`vp09.00.51.08`) / `ec-3` | `currentTime` 1,64→9,44 s; `state=1` | 284, **0 perdidos** | **859,3 / 1151,9 / 773,8 MiB** | **94,4 %** |

- **4 procesos** (`jupiter-webkitg`, 2 `WebKitWebProcess`, 1 `WebKitNetworkProcess`),
  **0 procesos vivos** al cerrar (también `rc=0` y `SALIDA` limpia).
- El audio negociado fue **E-AC-3 (`ec-3`)** en unas ejecuciones y **Opus** en otra
  (ambos decodificables: `avdec_eac3`/`opusdec`); el vídeo avanzó sin frames perdidos.
  **No se verificó sonido audible**: el entorno aislado no tiene servidor de audio
  (`[ALSOFT] Failed to connect PipeWire`, warning de GStreamer `Invalid channel
  positions`). Falta comprobar audio en escritorio real.
- **CPU ~94 % de un núcleo a 480p30** es con **llvmpipe + decodificación software**
  (sin GPU/VA-API en Xvfb); no es representativo de un escritorio con aceleración.
  La RAM en reproducción sube a ~859 MiB PSS (vs 790 MiB con la página cargada).
- **ABR de YouTube** eligió 480p30 o 720p60 según la ejecución; no seleccionó
  1080p60 ni 4K60 en estas pruebas (ventana 1280×860 o 1920×1080). Algunas cargas
  anónimas seguidas devolvieron `errorCode: "auth"` en `videoData` (bot-check de
  YouTube) y se resolvió reintentando; no es un fallo de códecs (el mismo vídeo
  reprodujo en las ejecuciones anteriores).
- El atajo **espacio** de YouTube (play/pause) funcionó al enviarlo con `xdotool`
  sobre la ventana; el resto de atajos propios sigue pendiente de prueba interactiva.

### Display real X11: 1080p60 (2026-12-24, ThinkPad X270 / Intel HD 520)

Prueba con el mismo equipo y vídeo que `docs/BENCHMARK.md` (Big Buck Bunny 4K60,
`aqz-KE-bpKQ`), en el escritorio real (`DISPLAY=:0.0`, perfil persistente
`/tmp/opencode/wk-desktop-profile`, `hw_accel=on-demand`), tras elegir 1080p en
YouTube y dejarla reproduciendo; medición de 8 s con `smaps_rollup` + ticks de
`/proc/<pid>/stat`:

| Navegador (misma máquina) | Procesos | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Códec / frames |
|---|---:|---:|---:|---:|---:|---|
| **WebKitGTK PoC 1080p60** (2026-12-24, display real) | **4** | **1102,6 MiB** | 1439,8 MiB | 999,9 MiB | **165,7 %** | VP9 (`vp09...303`) + E-AC-3; 1 perdido de 503 |
| CEF `master` 1080p60 VP9 (2026-12-18, `docs/BENCHMARK.md`) | 8 | 1146 MiB | — | — | 123,6 % | VP9 (`vp09.00.51.08`) |
| CEF `master` 1080p60 AV1 (`docs/BENCHMARK.md`) | 8 | 1058 MiB | — | — | 162,6 % | AV1 (`av01.0.09M.08`) |
| CEF `master` reposo nueva pestaña (`docs/BENCHMARK.md`) | 8 | 423 MiB | 928 MiB | — | 0,7 % | — |

- Desglose WebKitGTK: `WebKitWebProcess` del vídeo **956,8 MiB PSS** (919,1 privada),
  proceso de la app 49,9, otro `WebKitWebProcess` (¿barra/auxiliar?) 62,5,
  `WebKitNetworkProcess` 33,3. **0 procesos vivos** al cerrar (`rc=0`, `SALIDA`).
- **Comparación RAM:** a 1080p60 VP9 el PSS es **~43 MiB menor** que CEF VP9 (−3,8 %)
  y **~45 MiB mayor** que CEF AV1 (+4,2 %): prácticamente empatados. La gran ventaja de
  WebKitGTK sigue estando **en reposo** (~186–227 MiB PSS frente a 423 MiB de CEF).
- **CPU:** 165,7 % de un núcleo frente a 123,6 % de CEF VP9 (y ~162,6 % de CEF AV1);
  el render/decode de WebKitGTK es más costoso en esta prueba. No es 1:1: CEF `master`
  es el navegador completo (UI, pestañas, Escudos) y WebKitGTK es una PoC mínima de una
  vista; además no se verificó si WebKitGTK usa VA-API en este escritorio.
- **Audio:** pista E-AC-3 reproducida en el escritorio real (no se midió calidad sonora).
- El perfil persistente recordó la calidad 1080p; en una carga anónima nueva el ABR
  puede elegir 480p30–720p60 (ver sección anterior).

### Optimización H.264 + VA-API (`--force-h264`, 2026-12-24)

**Diagnóstico de esta GPU (Intel HD 520, Skylake):**
- `vainfo` (iHD 24.1.0 y también i965) expone VA-API para **H.264, HEVC y VP8**, pero
  **no para VP9 ni AV1**. El plugin `va` de GStreamer no trae `vavp9dec`; `msdkvp9dec`
  tiene rank `none` y falla al inicializar. Por tanto, VP9 se decodifica por software con
  `vp9dec` (libvpx, rank 256), que es mucho más costoso que H.264.
- En cambio, H.264 tiene `vah264dec` (rank 257, VA-API) y `GST_DEBUG=GST_ELEMENT_FACTORY:5`
  confirma que WebKitGTK crea `vah264dec` cuando YouTube sirve `avc1`.
- El vídeo local H.264 1080p60 con `vah264dec` (sin YouTube) consume solo **197,2 MiB
  PSS y 31,7 % de un núcleo** (0 frames perdidos de 212): el pipeline VA-API es ligero;
  el peso restante de YouTube es su página JS/DOM + búfer MSE (~48 s) + compositor.

**Cambio en la PoC:** `--force-h264` inyecta un `UserScript` que oculta VP9/AV1/HEVC a
`MediaSource.isTypeSupported` y `navigator.mediaCapabilities.decodingInfo`, forzando a
YouTube a elegir `avc1` (H.264). Comparación en display real X11 (mismo vídeo, 1080p):

| Variante (display real X11, 2026-12-24) | Procs | PSS | RSS sumado | Privada | CPU (% 1 núcleo) | Códec / frames |
|---|---:|---:|---:|---:|---:|---|
| WebKitGTK VP9 (sin flag) | 4 | 1102,6 MiB | 1439,8 MiB | 999,9 MiB | 165,7 % | VP9 + E-AC-3; 1 perdido de 503 |
| **WebKitGTK H.264 VA-API (`--force-h264`)** | 4 | **953,1 MiB** | 1291,9 MiB | 849,5 MiB | **159,1 %** | `avc1.64002A` + E-AC-3; **0 de 537** |
| WebKitGTK vídeo local H.264 1080p60 | 3 | 197,2 MiB | 387,6 MiB | 136,4 MiB | 31,7 % | `avc1` local; 0 de 212 |
| CEF `master` 1080p60 VP9 (`docs/BENCHMARK.md`) | 8 | 1146 MiB | — | — | 123,6 % | VP9 |
| CEF `master` 1080p60 AV1 (`docs/BENCHMARK.md`) | 8 | 1058 MiB | — | — | 162,6 % | AV1 |

- **Ganancia:** −149,5 MiB PSS (−13,6 %), −147,9 MiB RSS y −150,4 MiB privada frente a
  VP9 en la misma PoC; CPU −6,6 puntos (159,1 % vs 165,7 %). **0 frames perdidos**.
- **Frente a CEF `master`:** WebKitGTK H.264 queda **~193 MiB por debajo** de CEF VP9
  (1146 MiB PSS) y **~105 MiB por debajo** de CEF AV1 (1058 MiB PSS); el CPU queda similar
  a CEF AV1 (159,1 % vs 162,6 %) y por encima de CEF VP9 (123,6 %). CEF es el navegador
  completo; WebKitGTK sigue siendo una PoC mínima.
- `--hw-accel always` no ayudó: 1011,0 MiB PSS / 175,3 % CPU y YouTube bajó a 480p60 en
  esa corrida; `on-demand` (defecto) es mejor.
- **Trade-off:** H.264 comprime peor que VP9/AV1 (más ancho de banda) y en GPUs con VA-API
  VP9/AV1 conviene usar esos códecs; en esta Skylake no hay soporte VA-API para VP9/AV1,
  así que H.264 es la única vía de aceleración por hardware. El audio sigue siendo E-AC-3
  y no se verificó sonido audible en entorno aislado (en display real se reprodujo).

## Ejecuciones registradas (las añade `scripts/run-linux.sh`)

<!-- run-linux.sh añade aquí un bloque por ejecución; aún no hay ninguna. -->

---

## Ejecución 2026-12-24 09:46:44 -04

- **Etiqueta:** reposo fixture (Xvfb)
- **URL/fixture:** fixture interno embebido (load_html)
- **Opciones:** smoke=15s, seconds=10s, settle=4s, hw-accel=auto, cosmetic=sí, maximized=0, fullscreen=0
- **Notas:** —
- **Fecha/equipo:** 2026-12-24 09:46:44 -04 · `Linux Mint 22.2` · `Linux 7.0.0-44-generic x86_64`
- **webkit2gtk-4.1:** 2.52.6 · **gtk+-3.0:** 3.24.41
- **Rust/Cargo:** rustc 1.100.1 (20ddd0171 2026-11-25) / cargo 1.100.1 (3acc79c0c 2026-11-05)
- **Códecs GStreamer detectados:** aacparse av1dec avdec_aac avdec_h264 faad openh264 vaapidecodebin vah264dec vah265dec vp9dec
- **GPU/render:** OpenGL renderer string: llvmpipe (LLVM 20.1.2, 256 bits);OpenGL version string: 4.5 (Compatibility Profile) Mesa 25.2.8-0ubuntu0.24.04.5; · render nodes: /dev/dri/renderD128
- **Build:** `cargo build --release --locked` OK · binario `678784` bytes
- **Smoke (`--smoke 15`, timeout 40s, perfil temporal):** OK (rc=0, LOAD_FINISHED + autocierre + SALIDA)
  - `[+    192 ms] USER_AGENT Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15`
  - `[+   1074 ms] LOAD_FINISHED uri=http://jupiter-poc.local/fixture.html title=""`
  - `[+  15684 ms] SMOKE_TIMEOUT autocierre`
- **Medición (`scripts/measure.sh`):** rc=0

```text
[bench] label=reposo fixture (Xvfb) url=fixture-interno segundos=10 settle=4

[bench] RESULTADO label=reposo fixture (Xvfb)
  procesos: 3
  PSS: 186,4 MiB  (RSS sumado: 383,2 MiB, privada: 133,4 MiB)
  CPU ventana 10s: 3,6 % de un núcleo
  arranque interno (INICIO -> LOAD_FINISHED): 1063 ms
  pids: 187106 187132 187090
  detalle:
    187106   WebKitNetworkPr        PSS=14,1 MiB
    187132   WebKitWebProces        PSS=110,3 MiB
    187090   jupiter-webkitg        PSS=62,0 MiB
  procesos vivos tras cerrar: 0
```

**Checklist manual al probar en Linux:**
- [ ] Fixture: `window.__JUPITER_WK_INIT__ = sí (1)`, `#AC_ad` y `#cookie-banner` en `display: none`.
- [ ] YouTube 1080p60 y 4K60: vídeo+audio, códec real en «Estadísticas para nerds», frames perdidos.
- [ ] H.264/AAC: sondas de la fixture + reproducción real (depende de plugins GStreamer).
- [ ] RAM/CPU/procesos/arranque comparados con CEF en la misma máquina.
- [ ] F5, F11, F12, Alt+←/→ y cierre limpio con Ctrl+Q (0 procesos huérfanos).
- [ ] DRM (Widevine) y webs reales anotadas (esperado: Widevine no de fábrica).

> Cifras de esta ejecución: solo válidas en este equipo y sesión. Pendiente de revisar
> la columna «Resultado» de la plantilla de arriba si se quiere el resumen en tabla.

---

## Ejecución 2026-12-24 09:47:26 -04

- **Etiqueta:** example.com en reposo (Xvfb)
- **URL/fixture:** https://example.com/
- **Opciones:** smoke=15s, seconds=10s, settle=4s, hw-accel=auto, cosmetic=sí, maximized=0, fullscreen=0
- **Notas:** —
- **Fecha/equipo:** 2026-12-24 09:47:26 -04 · `Linux Mint 22.2` · `Linux 7.0.0-44-generic x86_64`
- **webkit2gtk-4.1:** 2.52.6 · **gtk+-3.0:** 3.24.41
- **Rust/Cargo:** rustc 1.100.1 (20ddd0171 2026-11-25) / cargo 1.100.1 (3acc79c0c 2026-11-05)
- **Códecs GStreamer detectados:** aacparse av1dec avdec_aac avdec_h264 faad openh264 vaapidecodebin vah264dec vah265dec vp9dec
- **GPU/render:** OpenGL renderer string: llvmpipe (LLVM 20.1.2, 256 bits);OpenGL version string: 4.5 (Compatibility Profile) Mesa 25.2.8-0ubuntu0.24.04.5; · render nodes: /dev/dri/renderD128
- **Build:** `cargo build --release --locked` OK · binario `678784` bytes
- **Smoke (`--smoke 15`, timeout 40s, perfil temporal):** OK (rc=0, LOAD_FINISHED + autocierre + SALIDA)
  - `[+    199 ms] USER_AGENT Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15`
  - `[+   1198 ms] LOAD_FINISHED uri=https://example.com/ title="Example Domain"`
  - `[+  15232 ms] SMOKE_TIMEOUT autocierre`
- **Medición (`scripts/measure.sh`):** rc=0

```text
[bench] label=example.com en reposo (Xvfb) url=https://example.com/ segundos=10 settle=4

[bench] RESULTADO label=example.com en reposo (Xvfb)
  procesos: 3
  PSS: 188,2 MiB  (RSS sumado: 395,9 MiB, privada: 132,3 MiB)
  CPU ventana 10s: 0,0 % de un núcleo
  arranque interno (INICIO -> LOAD_FINISHED): 1154 ms
  pids: 187658 187642 187684
  detalle:
    187658   WebKitNetworkPr        PSS=24,8 MiB
    187642   jupiter-webkitg        PSS=61,5 MiB
    187684   WebKitWebProces        PSS=101,9 MiB
  procesos vivos tras cerrar: 0
```

**Checklist manual al probar en Linux:**
- [ ] Fixture: `window.__JUPITER_WK_INIT__ = sí (1)`, `#AC_ad` y `#cookie-banner` en `display: none`.
- [ ] YouTube 1080p60 y 4K60: vídeo+audio, códec real en «Estadísticas para nerds», frames perdidos.
- [ ] H.264/AAC: sondas de la fixture + reproducción real (depende de plugins GStreamer).
- [ ] RAM/CPU/procesos/arranque comparados con CEF en la misma máquina.
- [ ] F5, F11, F12, Alt+←/→ y cierre limpio con Ctrl+Q (0 procesos huérfanos).
- [ ] DRM (Widevine) y webs reales anotadas (esperado: Widevine no de fábrica).

> Cifras de esta ejecución: solo válidas en este equipo y sesión. Pendiente de revisar
> la columna «Resultado» de la plantilla de arriba si se quiere el resumen en tabla.

---

## Ejecución 2026-12-24 09:48:06 -04

- **Etiqueta:** YouTube 1080p60 (Xvfb)
- **URL/fixture:** https://www.youtube.com/watch?v=aqz-KE-bpKQ
- **Opciones:** smoke=25s, seconds=15s, settle=8s, hw-accel=auto, cosmetic=sí, maximized=0, fullscreen=0
- **Notas:** —
- **Fecha/equipo:** 2026-12-24 09:48:06 -04 · `Linux Mint 22.2` · `Linux 7.0.0-44-generic x86_64`
- **webkit2gtk-4.1:** 2.52.6 · **gtk+-3.0:** 3.24.41
- **Rust/Cargo:** rustc 1.100.1 (20ddd0171 2026-11-25) / cargo 1.100.1 (3acc79c0c 2026-11-05)
- **Códecs GStreamer detectados:** aacparse av1dec avdec_aac avdec_h264 faad openh264 vaapidecodebin vah264dec vah265dec vp9dec
- **GPU/render:** OpenGL renderer string: llvmpipe (LLVM 20.1.2, 256 bits);OpenGL version string: 4.5 (Compatibility Profile) Mesa 25.2.8-0ubuntu0.24.04.5; · render nodes: /dev/dri/renderD128
- **Build:** `cargo build --release --locked` OK · binario `678784` bytes
- **Smoke (`--smoke 25`, timeout 50s, perfil temporal):** OK (rc=0, LOAD_FINISHED + autocierre + SALIDA)
  - `[+    198 ms] USER_AGENT Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15`
  - `[+   7151 ms] LOAD_FINISHED uri=https://www.youtube.com/watch?v=aqz-KE-bpKQ title="Big Buck Bunny 60fps 4K - Official Blender Foundation Short Film - YouTube"`
  - `[+  25483 ms] SMOKE_TIMEOUT autocierre`
- **Medición (`scripts/measure.sh`):** rc=0

```text
[bench] label=YouTube 1080p60 (Xvfb) url=https://www.youtube.com/watch?v=aqz-KE-bpKQ segundos=15 settle=8

[bench] RESULTADO label=YouTube 1080p60 (Xvfb)
  procesos: 4
  PSS: 789,9 MiB  (RSS sumado: 1076,8 MiB, privada: 705,1 MiB)
  CPU ventana 15s: 19,3 % de un núcleo
  arranque interno (INICIO -> LOAD_FINISHED): 9735 ms
  pids: 188664 188565 188546 189095
  detalle:
    188664   WebKitWebProces        PSS=697,8 MiB
    188565   WebKitNetworkPr        PSS=31,0 MiB
    188546   jupiter-webkitg        PSS=59,6 MiB
    189095   WebKitWebProces        PSS=32,2 MiB
  procesos vivos tras cerrar: 0
```

**Checklist manual al probar en Linux:**
- [ ] Fixture: `window.__JUPITER_WK_INIT__ = sí (1)`, `#AC_ad` y `#cookie-banner` en `display: none`.
- [ ] YouTube 1080p60 y 4K60: vídeo+audio, códec real en «Estadísticas para nerds», frames perdidos.
- [ ] H.264/AAC: sondas de la fixture + reproducción real (depende de plugins GStreamer).
- [ ] RAM/CPU/procesos/arranque comparados con CEF en la misma máquina.
- [ ] F5, F11, F12, Alt+←/→ y cierre limpio con Ctrl+Q (0 procesos huérfanos).
- [ ] DRM (Widevine) y webs reales anotadas (esperado: Widevine no de fábrica).

> Cifras de esta ejecución: solo válidas en este equipo y sesión. Pendiente de revisar
> la columna «Resultado» de la plantilla de arriba si se quiere el resumen en tabla.
