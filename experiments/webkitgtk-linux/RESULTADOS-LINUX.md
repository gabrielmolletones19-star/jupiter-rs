# Resultados en Linux — PoC WebKitGTK (experimental)

> **MEDICIONES REALES AÑADIDAS EL 2026-12-24** en Linux Mint 22.2 x86_64
> (Xvfb, OpenGL llvmpipe, WebKitGTK 2.52.6, GTK 3.24.41). La tabla siguiente se
> actualizó con las tres ejecuciones registradas al final. Las sondas JS de la fixture
> (códecs/EME/WebGL/cosméticos) se volcaron al log con `PROBES ...` el 2026-12-24 y
> están reflejadas en la matriz funcional; **la reproducción real de YouTube, los
> atajos y las webs reales siguen pendientes** de prueba interactiva/escritorio real.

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
| YouTube 1080p60 (página; playback sin verificar) | 2026-12-24 | 4 | 789,9 | 1076,8 | 705,1 | 19,3 % | 9735 | 0 | ⚠️ título carga; falta reproducir |
| YouTube 4K60 (anotar códec) | _(pendiente)_ | — | — | — | — | — | — | — | — |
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
| YouTube 1080p60 | vídeo+audio fluidos; códec real | ⚠️ carga página/título; playback sin verificar | 4 proc / 789,9 MiB PSS |
| YouTube 4K60 | reproducción aceptable o limitación anotada | _(pendiente)_ | |
| Atajos F5/F11/F12/Alt+←/→/Ctrl+Q | funcionan | _(pendiente)_ | falta prueba interactiva (Xvfb/xdotool) |
| Cierre limpio | 0 procesos huérfanos | ✅ 0 vivos en las 3 ejecuciones | |
| Webs reales (Wikipedia, GitHub, HN, X, WhatsApp Web, etc.) | anotar fallos/parches | _(pendiente)_ | |

### Qué mirar al probar (checklist)

- [x] **Fixture**: abre sin URL; todo cosmético oculto, sondas en verde o con motivo claro (2026-12-24).
- [x] **Códecs H.264/AAC**: `MediaSource.isTypeSupported` sí en H.264/AAC/VP9/AV1/HEVC; `gst-inspect-1.0` muestra `avdec_h264`, `avdec_aac`, `vp9dec`, `av1dec` (2026-12-24).
- [ ] **YouTube 1080p60 y 4K60**: anotar códec (Estadísticas para nerds: `av01`/`vp09`/`avc1`), audio, frames perdidos y si usa VA-API o software.
- [ ] **RAM / CPU / procesos**: comparar con CEF en la misma sesión; PSS de `smaps_rollup` es la métrica principal.
- [ ] **Arranque**: `INICIO → LOAD_FINISHED` del log y `time` de pared con perfil nuevo.
- [x] **Cierre limpio**: tras `--smoke`/Ctrl+Q/cerrar ventana, 0 procesos de la app y de WebKit hijos (3 ejecuciones Xvfb).
- [ ] **Estabilidad**: sin caídas de `WebKitWebProcess`; probar pestaña/ventana, F11, F12 y `--fullscreen`.
- [x] **DRM**: Widevine y ClearKey fallan (`EME no disponible`: la API EME no existe en este build de WebKitGTK 2.52.6).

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
