# S5 — Evaluación y puerta de promoción del laboratorio Servo

> Fecha: **2026-12-22** · Rama `experiments/servo-shell` (`e5457ce`, sin merge a `master`)
> · Ámbito: Linux ThinkPad X270 / Xvfb aislado · Evidencia: `s0/`–`s4b/`, `docs/BENCHMARK.md`.
> **Veredicto corto: SERVO SE QUEDA EN LABORATORIO. No se promociona a `master` ni se
> ofrece como navegador principal o “modo ligero” público con el estado actual.**

## 1. Qué se ha demostrado (S0–S4b)

| Hito | Evidencia real |
|---|---|
| S0 shell mínimo | Servo 0.9.0 embebido, ventana winit, local/HTTP, teclado/ratón/rueda; 1 proc/47 hilos, 235,6 MiB PSS, arranque 0,187 s; build limpio 25:13 (clang 18), `MOZJS_FROM_SOURCE=1` 46:42 (clang 19), binario ~151–152 MiB. |
| S1 navegación | 1–3 `WebView` por pestaña en un rendering context, Ctrl+L overlay, atajos, atrás/adelante/recarga, multiproceso; smoke 6/6 (31/31 checks); 3 pestañas +6,85 MiB PSS en 1 proc. |
| S2a–S2b `jupiter://` + `jupiter-core` | `servo-s2-shell` reutiliza `jupiter-core`: newtab, settings, history, bookmarks, downloads, games, palette, shields/passwords/profiles/updates (render), config/session; persistencia real y `--restore-session`; 47/47 checks. |
| S2c Memory Saver + Escudos | `page_state` snapshot/restore al dormir/despertar WebView; Escudos con bloqueo de red real (`load_web_resource` + `intercept().cancel()`), cosméticos/scriptlets/cookies/YouTube; 128/128 checks; mp 3 pestañas 270,32→248,20 MiB PSS (−22,1; −2 procs). **Sin API de descargas en Servo 0.9.0.** |
| S3 matriz real | 15 escenarios, 15/15 salidas 0, 0 crashes: Wikipedia ES/HN/MercadoLibre/OSM/local-heavy/login real OK; GitHub/Google Docs/YouTube/Reddit/AliExpress/Excalidraw parciales; Mastodon falla. Faltan `IntersectionObserver`, `indexedDB`, `ResizeObserver`, `fetchStart`. |
| S4a medios | `media-gstreamer` + GStreamer 1.24.2; playback local VP9/VP8/H.264+AAC y H.264 progresivo remoto OK (`readyState=4`, `currentTime` avanza); audio audible no verificable en Xvfb; YouTube bloqueado por falta de MSE. |
| S4b WebGL/WebGPU + audio + S2d | WebGL1/2 reales con llvmpipe (draw/píxel OK), WebGPU `navigator.gpu`/adaptador Intel HD 520/device (sin benchmark); audio aislado PipeWire sink nulo (`sink-input RUNNING`, 12/12; sin altavoz real); historial propio por pestaña 14/14 tras dormir/restore; binario 174,30 MiB, +18,60 MiB sobre S4a; +18–61 MiB PSS según escenario. |

## 2. Puerta de promoción — scorecard

Criterio orientativo del plan: **≥30 % menos RAM/PSS y procesos que CEF en la misma
máquina, sin empeorar CPU/1080p, pasando la matriz de webs/formularios/login**. Añadidos
necesarios para un navegador promedio: distribución, seguridad, medios/DRM, audio real,
descargas, chrome persistente y mantenimiento.

| Criterio | Resultado | Evidencia |
|---|---|---|
| ≥30 % menos PSS/procesos en reposo | **Parcial / favorable en shell mínimo, no comparable 1:1** | S2b newtab: 1 proc / 257,02 MiB PSS vs CEF Linux/Xvfb 6 procs / 448,8 MiB PSS (−42,7 % PSS, −83,3 % procs); S4b control 275,54 MiB (+ features WebGL/WebGPU). Faltan medios/DRM/chrome/downloads equivalentes. |
| RAM multipestaña / Memory Saver | **Parcial** | S2c mp 3 pestañas: 270,32→248,20 MiB PSS (−8,18 %), −2 procs, −30 hilos; mono −1,58 MiB. Referencia CEF MSv3: −41,1 MiB, −2 procs (no 1:1). |
| CPU/1080p no peor | **No supera / no verificable** | YouTube no arranca (`MediaSource`/MSE ausente); playback local 320×240 software 95–98 % de 1 núcleo; `servo-media-gstreamer 0.9.0` elimina plugins VA-API en Linux. |
| Matriz de compatibilidad | **Parcial** | S3: OK Wikipedia/HN/ML/OSM/local-heavy/login real; parciales GitHub, Google Docs, YouTube, Reddit, AliExpress, Excalidraw; falla Mastodon; APIs ausentes `IntersectionObserver`, `indexedDB`, `ResizeObserver`, `PerformanceNavigationTiming.fetchStart`. |
| Medios/códecs | **Parcial** | GStreamer local y H.264 progresivo OK; **MSE/`MediaSource`/`MediaCapabilities` no existen en Servo 0.9.0** → YouTube 1080p/4K no reproduce (no es problema de códec ni red); H.264/AAC/AV1/VP9 del sistema; DRM/Widevine fuera de alcance. |
| GPU/WebGL/WebGPU | **Prometedor en software, insuficiente** | WebGL1/2 reales con llvmpipe; WebGPU adapter/device Intel HD 520 sin benchmark; sin VA-API; Xvfb software. |
| Audio | **No verificado en altavoces** | Pila PipeWire aislada + sink nulo: `sink-input` activo `RUNNING`; falta salida real de escritorio. |
| Distribución/tamaño | **Favorable en binario, no en madurez** | 174,30 MiB S4b vs runtime CEF Windows ~435 MB + exe; coste de build 25–47 min, target 6,93 GiB; multiplataforma/Servo aún joven. |
| Producto/paridad | **Insuficiente** | Sin chrome/barra/pestañas persistentes nativas, sin popups/cierre completos, **sin API de descargas nativas**, sin importación nativa completa, paleta parcial, sin extensiones; `jupiter-core` reutilizado en 11 páginas pero no toda la UX CEF. |
| Seguridad/mantenimiento | **Riesgo alto** | Servo 0.9.0 en evolución mensual, API de embedding cambiante; política upstream “No AI” (no parches de IA); sandbox/DRM/medios no paridad; sin validación Windows. |

## 3. Decisión

**No promocionar** `experiments/servo-shell` a `master` en ninguna de sus formas actuales:

- **No** sustituir CEF como motor principal (Linux/Windows) ni cambiar el default.
- **No** publicar todavía un “modo ligero” de usuario: faltan MSE/YouTube, APIs web
  básicas, audio real, VA-API/DRM, chrome persistente y descargas; el ahorro medido es de
  un shell mínimo sin paridad funcional y no se ha validado con webs pesadas equivalentes.
- **Sí** conservar el laboratorio como referencia reproducible y aprendizaje:
  `jupiter-core` funciona sin CEF; WebGL/WebGPU/medios/escudos/Memory Saver/historial propio
  son hitos reales; los scripts/JSON/capturas de S0–S4b quedan en la rama.
- La PoC **WebView2 Windows** (`experiments/webview2-windows`) sigue la misma decisión: no
  promocionada (RAM/procesos/CPU 4K peores que CEF); queda como laboratorio Windows.
- **CEF/Chromium sigue siendo el único navegador estable de `master`.**

## 4. Qué haría falta para reabrir la puerta

1. **MSE/`MediaSource` + `MediaCapabilities`** en Servo (o parche mantenido fuera de
   upstream respetando su política) y reproducir YouTube 1080p/4K real con métricas de
   frames/CPU/RAM.
2. **APIs web faltantes**: `IntersectionObserver`, `indexedDB`, `ResizeObserver`,
   `PerformanceNavigationTiming.fetchStart`, etc., hasta que GitHub/Google Docs/Reddit/
   Mastodon/Excalidraw pasen la matriz sin parches frágiles.
3. **Medios/GPU reales**: VA-API/V4L2/FFmpeg o equivalente para vídeo hardware; WebGPU con
   benchmark real; audio verificado en altavoces y/o sink real de escritorio.
4. **Paridad de producto**: chrome persistente y popups, descargas nativas (API de
   embedding), importación de datos, acciones de paleta, accesibilidad/IME, seguridad y
   sandbox; validación multiplataforma (Windows/Linux).
5. **Benchmark 1:1 con paridad de funciones** frente a CEF en la misma máquina (RAM, PSS,
   procesos, CPU/1080p/4K, arranque, tamaño) y matriz de webs/formularios/login.
6. **Seguimiento upstream**: reevaluar en releases mensuales de Servo; no perseguir commits
   diarios. Mientras tanto, congelar el laboratorio en S4b y no invertir más builds/parches
   grandes salvo que aparezca MSE/medios o una release que cambie el balance.

## 5. Recomendación para el equipo

- **Corto plazo**: mantener `master` CEF + `jupiter-core`; priorizar en main CEF lo que sí
  acerca al usuario promedio (instalador Windows/ISCC + firma/release, decisión H.264/AAC,
  renderizado/estabilidad, presets de tema ya hechos, i18n/CI si se quiere).
- **Servo**: queda como laboratorio documentado (`experiments/servo-shell` en `e5457ce`),
  sin merge; revisar próximas releases mensuales de Servo y repetir S4c/S5 solo si
  aparecen MSE/APIs/medios que justifiquen el esfuerzo.
- **WebView2**: mantener como PoC Windows documentada; si se retoma, integrarla detrás de
  `EngineBackend` y medir de nuevo, nunca como sustituto de CEF en Linux.

## 6. Reproducir

- `s0/REPORT.md`, `s1/REPORT.md`, `s2/REPORT.md`, `REPORT-S2B.md`, `REPORT-S2C.md`,
  `s3/REPORT.md`, `s4/REPORT.md`, `s4b/REPORT.md`.
- Resumen central: `docs/BENCHMARK.md` (secciones Servo 0.9.0) y `docs/PLAN-EJECUCION.md`.
- Rama: `experiments/servo-shell` (`e5457ce`), worktree local `/tmp/opencode/wt-servo2`.
