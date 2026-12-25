# Benchmark de rendimiento — resumen

> Mediciones vigentes de referencia y cómo medir. La bitácora completa (cada PR, cada máquina,
> metodología y cifras antiguas) está congelada en
> [`historial/BENCHMARK-2026-12.md`](historial/BENCHMARK-2026-12.md) (171 KB).
> Cada PR de rendimiento añade su resultado aquí (resumen) y al histórico si hace falta detalle.

## Cómo se mide

- **Build**: release (`cargo build --release --locked`, CEF 158.1.1), perfil temporal aislado,
  CDP apagado salvo `JUPITER_CDP_PORT>0`.
- **Linux**: PSS sumado de todos los procesos (`/proc/<pid>/smaps_rollup`); CPU en % de **un
  núcleo** (4 núcleos = 400 %) con delta de ticks de `/proc/<pid>/stat`; procesos vivos al cerrar
  (0 huérfanos). Script de apoyo: `scripts/bench.sh`.
- **Windows**: Working Set (WS) sumado (`Get-Process ... Measure-Object WorkingSet64 -Sum`) y
  memoria privada; CPU como delta de la propiedad `CPU` en una ventana de 10 s (el % del
  Administrador de tareas es sobre todos los hilos: 1 % de 12 hilos = 0,12 de un núcleo). Script:
  `scripts/bench.ps1`.
- **Vídeo**: misma URL/calidad forzada, `video.getVideoPlaybackQuality()` (frames perdidos) y
  `movie_player.getStatsForNerds()` (códec/resolución). No mezclar mediciones de SO/máquinas
  distintas ni comparar contextos diferentes (display real vs Xvfb/llvmpipe) sin indicarlo.

## Referencia Linux — ThinkPad X270 (Intel HD 520 Skylake, 4 hilos, 7,8 GiB)

Máquina de Gabriel (`gabriel-linux`). CEF = `master`; WebKitGTK = PoC
`experiments/webkitgtk-linux`; wry = PoC `experiments/wry-tauri`.

| Escenario | Procesos | PSS | CPU (1 núcleo) | Notas |
|---|---:|---:|---:|---|
| CEF · reposo, nueva pestaña (display real) | 8 | 423 MiB | 0,7 % | RSS sumado 928 MiB |
| CEF · YouTube 1080p60 AV1 (display real) | 8 | 1058 MiB | 162,6 % | `av01.0.09M.08` |
| CEF · YouTube 1080p60 VP9 (display real) | 8 | 1146 MiB | 123,6 % | `vp09.00.51.08` |
| CEF · YouTube 4K60 VP9 (display real) | 8 | 1380 MiB | 276,1 % | 115/497 frames perdidos (~23 %), software |
| CEF · 3 pestañas, 2 dormidas (Xvfb) | 7 | 462,6 MiB | 0,60 % | desde 9 procs/503,7 MiB con 3 despiertas (−41,1 MiB PSS) |
| CEF · fila de flags (`SitePerProcess` off, límite renderers) | 10–12 | ~565–585 MiB | — | mejor caso ~−3,4 % PSS; no promocionado |
| WebKitGTK · reposo fixture (Xvfb/llvmpipe) | 3 | 186,4 MiB | 3,6 % | 133,4 privada; arranque 1063 ms |
| WebKitGTK · `example.com` (Xvfb) | 3 | 188,2 MiB | 0,0 % | arranque 1154 ms |
| WebKitGTK · YouTube 1080p60 VP9 (display real) | 4 | 1102,6 MiB | 165,7 % | 1 frame perdido/503; 999,9 privada |
| WebKitGTK · YouTube 1080p60 H.264+VA-API (display real) | 4 | 953,1 MiB | 159,1 % | `vah264dec`, 0/537 perdidos; −149,5 MiB vs VP9 |
| WebKitGTK · vídeo local H.264 1080p60 (display real) | 3 | 197,2 MiB | 31,7 % | 0/212 frames; el pipeline VA-API es ligero |
| wry · `hide` 1/3/5 pestañas (Xvfb) | 4/6/8 | 243,7/292,5/356,5 MiB | 25,8/19,4/19,9 % | CPU de llvmpipe |
| wry · `discard` 1/3/5 pestañas (Xvfb) | 4 | ~227 MiB | 21,8–29,6 % | ~552 MiB RSS; −129,5 MiB PSS (36 %) con 5 vs `hide` |
| Servo S0 · fixture (Xvfb/llvmpipe) | 1 | 235,6 MiB | 4,7 % | sin medios/GPU; S5: no promocionar |
| WebView2 · PoC arranque (Windows) | — | — | — | ~608 ms vs CEF ~1663 ms; exe 409 KB vs runtime CEF ~435 MB |

**Lectura**: en reposo CEF está en ~5 procs/~300 MiB WS (Windows) y 8/423 MiB PSS (Linux
display real). Memory Saver recorta ~40–87 MiB al dormir 2 de 3 pestañas. WebKitGTK ahorra
mucho en reposo (−56 % PSS) y con H.264+VA-API queda por debajo de CEF en 1080p (−10 a −17 %),
pero su CPU no mejora a CEF VP9 y no tiene DRM; el techo de compatibilidad sigue siendo H.264/AAC
y DRM en CEF.

## Referencia Windows — Victus (AMD, 12 hilos, Windows 11)

Máquina de Gabriel (`gabriel-windows`). CEF = `master`; WebView2 = PoC `experiments/webview2-windows`.

| Escenario | Procesos | WS | Privada | CPU (de un núcleo) | Notas |
|---|---:|---:|---:|---:|---|
| CEF · reposo, nueva pestaña | 5 | 307 MiB | 198 MiB | 0,02 | 0,14 % total |
| CEF · YouTube 4K60 AV1 | 7 | 1289 MiB | 1147 MiB | 0,23–0,25 | AV1 HW (`powerEfficient=true`) |
| CEF · 3 pestañas despiertas | 7 | 419 MiB | 248 MiB | — | 
| CEF · 3 pestañas, 2 dormidas (MSv2) | 5 | 306 MiB | 189 MiB | — | −113 MiB WS |
| CEF · 4 pestañas al arrancar (1 activa + 3 dormidas) | 5 | 278 MiB | 149 MiB | — | vs 8/477/249 todas despiertas |
| CEF · Memory Saver v3 (3→2 dormidas) | 7→5 | 411→324 MiB | 225→209 MiB | ~0 | `paging.bin` 262 B; `sleep_never` OK |
| CEF · SegmentHeap (3 webs de fondo) | 8 | 682/679 vs 698/714 | 415/416 vs 429/460 | — | manifest desde el arranque |
| WebView2 159 · reposo nueva pestaña | 7 | 327 MiB | 159 MiB | 0,02 | 0,19 % total; +20 MiB WS vs CEF |
| WebView2 159 · YouTube 1080p60 AV1 | 8 | 979 MiB | 686 MiB | 0,21 | `av01.0.09M.08` |
| WebView2 159 · YouTube 4K60 AV1 | 8 | 1103 MiB | 844 MiB | **0,42** | CEF 0,23–0,25 (+~75 % CPU) |
| WebView2 159 · 3 pestañas, 2 suspendidas | 9 | 378 MiB | 244 MiB | — | vs 444 MiB sin suspender (−66 MiB, −15 %) |

- **Distribución**: `jupiter-rs.exe` ~7 MB; runtime CEF ~435 MB en 243 archivos (`libcef.dll`
  288,5 MB); instalador v0.2.3 144,7 MB, portable 199,0 MB. PoC WebView2: exe 409 KB + runtime
  Edge del sistema.
- **Arranque**: CEF hasta título con perfil nuevo ~1663 ms (medición aproximada); WebView2
  608 ms hasta `NAV_DONE`. Linux: WebKitGTK 1063–1154 ms; wry ventana 179–206 ms / barra
  738–893 ms / primera carga 842–950 ms (Xvfb).
- **WebKitGTK/WebView2** solo son comparables en el contexto indicado; no mezclar Xvfb/llvmpipe
  con display real ni máquinas distintas.

## Reglas al añadir mediciones

1. Indica **SO, máquina/CPU/GPU, build (release/commit), contexto (display real/Xvfb, llvmpipe o
   GPU)** y qué se comparó.
2. Anota antes/después en el PR; si el cambio es de rendimiento, añade fila a esta tabla.
3. Si el detalle es largo (varias repeticiones, comandos, capturas), guárdalo en el PR y enlaza;
   solo pasa a `docs/historial/` cuando se archive una camada de mediciones.
4. Para cambios de UI, añade al menos un smoke funcional (Xvfb/X11 o Windows) además de la cifra.
