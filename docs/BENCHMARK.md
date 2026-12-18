# Benchmark de rendimiento — Jupiter Rust (Linux)

Fecha: 2026-12-18. Equipo: ThinkPad X270 (4 hilos, 7,8 GiB RAM, gráficos Intel HD 520 /
Skylake, Linux Mint Xfce con X11). Build: **release** (`cargo build --release`), CEF 158.1.1.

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

**Windows / Victus:** pendiente de repetir este mismo benchmark (mismo vídeo, calidades y
método) y comprobar en `SystemInfo`/`mediaCapabilities` si la GPU decodifica VP9/AV1 por hardware.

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
