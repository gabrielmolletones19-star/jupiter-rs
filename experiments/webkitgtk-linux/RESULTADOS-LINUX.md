# Resultados en Linux — PoC WebKitGTK (experimental)

> **PENDIENTE DE EJECUTAR EN LINUX. NO HAY MEDICIONES TODAVÍA.**
> Este archivo se creó en el equipo Windows (Victus), donde no se puede compilar ni
> ejecutar WebKitGTK/GTK3. Es una **plantilla**; las cifras reales las añade
> `scripts/run-linux.sh` al ejecutarse en el Linux de Gabriel (previsto: ThinkPad X270,
> Linux Mint Xfce, Intel HD 520, 4 hilos, 7,8 GiB) o las escribe él a mano.
> **No inventar ni copiar cifras de CEF/WebView2/Servo como si fueran de esta PoC.**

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
| Fixture interno en reposo | _(pendiente)_ | — | — | — | — | — | — | — | — |
| `example.com` en reposo | _(pendiente)_ | — | — | — | — | — | — | — | — |
| YouTube 1080p60 (anotar códec) | _(pendiente)_ | — | — | — | — | — | — | — | — |
| YouTube 4K60 (anotar códec) | _(pendiente)_ | — | — | — | — | — | — | — | — |
| Fixture con `--no-cosmetic` | _(pendiente)_ | — | — | — | — | — | — | — | — |

Referencia **de CEF** en la misma máquina (ya medida en `docs/BENCHMARK.md`, X270,
2026-12-18; **no es medición de WebKitGTK**): reposo nueva pestaña 8 procesos / 423 MiB
PSS / 0,7 % CPU de un núcleo; YouTube 1080p60 AV1 8 / 1058 MiB / 162,6 %; YouTube 4K60
VP9 8 / 1380 MiB / 276,1 %. La PoC WebKitGTK está **sin medir**.

### Matriz funcional a comprobar en Linux

| Prueba | Esperado / criterio | Resultado real | Notas |
|---|---|---|---|
| Fixture: `__JUPITER_WK_INIT__` | `sí (1)` | _(pendiente)_ | |
| Fixture: `#AC_ad` y `#cookie-banner` | `display: none` con cosmético; visibles con `--no-cosmetic` | _(pendiente)_ | |
| Fixture: `MediaSource` H.264 (avc1) | depende de plugins GStreamer (`gstreamer1.0-libav`) | _(pendiente)_ | |
| Fixture: `MediaSource` AAC (mp4a) | depende de plugins GStreamer | _(pendiente)_ | |
| Fixture: VP9 / AV1 / HEVC | anotar sí/no y plugin usado | _(pendiente)_ | |
| `mediaCapabilities` H.264 1080p60 | `supported`/`smooth`/`powerEfficient` | _(pendiente)_ | |
| EME Widevine / ClearKey | Widevine probable no; ClearKey probable sí | _(pendiente)_ | |
| WebGL / WebGL2 | renderer (VA-API/Mesa/llvmpipe) | _(pendiente)_ | |
| `example.com` | carga y título `Example Domain` | _(pendiente)_ | |
| YouTube 1080p60 | vídeo+audio fluidos; códec real | _(pendiente)_ | |
| YouTube 4K60 | reproducción aceptable o limitación anotada | _(pendiente)_ | |
| Atajos F5/F11/F12/Alt+←/→/Ctrl+Q | funcionan | _(pendiente)_ | |
| Cierre limpio | 0 procesos huérfanos | _(pendiente)_ | |
| Webs reales (Wikipedia, GitHub, HN, X, WhatsApp Web, etc.) | anotar fallos/parches | _(pendiente)_ | |

### Qué mirar al probar (checklist)

- [ ] **Fixture**: abre sin URL; todo cosmético oculto, sondas en verde o con motivo claro.
- [ ] **Códecs H.264/AAC**: `gst-inspect-1.0 | grep -E 'avdec_h264|avdec_aac|vp9dec|av1dec|dav1d|vaapidecodebin'`; si faltan, instalar plugins antes de culpar al motor.
- [ ] **YouTube 1080p60 y 4K60**: anotar códec (Estadísticas para nerds: `av01`/`vp09`/`avc1`), audio, frames perdidos y si usa VA-API o software.
- [ ] **RAM / CPU / procesos**: comparar con CEF en la misma sesión; PSS de `smaps_rollup` es la métrica principal.
- [ ] **Arranque**: `INICIO → LOAD_FINISHED` del log y `time` de pared con perfil nuevo.
- [ ] **Cierre limpio**: tras `--smoke`/Ctrl+Q/cerrar ventana, 0 procesos de la app y de WebKit hijos.
- [ ] **Estabilidad**: sin caídas de `WebKitWebProcess`; probar pestaña/ventana, F11, F12 y `--fullscreen`.
- [ ] **DRM**: comprobar que Widevine falla (esperado) y anotar si ClearKey responde.

## Ejecuciones registradas (las añade `scripts/run-linux.sh`)

<!-- run-linux.sh añade aquí un bloque por ejecución; aún no hay ninguna. -->
