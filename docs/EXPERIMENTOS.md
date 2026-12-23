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

### `experiments/webview2-windows-avances` (Windows, en curso)
- Base: `experiments/webview2-windows` (`c8e0f45`), PoC `experiments/webview2-windows/` con
  `webview2-com = "=0.39.1"` y `windows = "0.62.2"`.
- Ya medido en la base: exe 409 KB vs ~435 MB de CEF; arranque ~0,6 s vs ~1,7 s; códecs
  H.264/AAC/AV1/VP9 hardware y DRM PlayReady/Widevine vía runtime Edge; en reposo 7 proc /
  327 MiB WS vs CEF 5 / 307 MiB; en YouTube 4K60 AV1 1103 MiB WS y 0,42 núcleo vs 1289 MiB y
  0,24 (menos memoria, +75 % CPU). No es más ligero en RAM en reposo, sí en distribución,
  arranque y códecs.
- En curso (subagente): avance de la PoC (multipestaña/barra/navegación) + informe en
  `experiments/webview2-windows/README.md`/`REPORT.md` de la rama. Pendiente de evaluar.

### `experiments/webkitgtk-linux` (Linux, en curso)
- Rama nueva desde `master`; crate PoC en `experiments/webkitgtk-linux/` con WebKitGTK.
- Objetivo: medir en Linux si WebKitGTK (libs del sistema) es realmente más ligero que CEF
  en RAM/distribución, con qué límites de códecs (GStreamer) y DRM, y qué implicaría cambiar
  el shell (GTK/otro) al no haber CEF Views sin CEF.
- En curso (subagente): código PoC + README/REPORT con pasos para compilar y medir en Linux.
  **No compilado en Windows**; Gabriel debe validarlo en su PC Linux.
- Nota: WebKitGTK no existe como backend oficial en Windows (solo Linux/WPE).

### `experiments/wry-tauri` (Windows + Linux, en curso)
- Rama nueva desde `master`; crate PoC `experiments/wry-poc/` con `wry` (+ `tao`/`winit`).
- Objetivo: evaluar `wry` (WebView2 en Windows, WebKitGTK en Linux) y la capa Tauri: peso,
  arranque, memoria, multipestaña (varias WebViews), integración con la UI nativa y coste de
  mantener un shell distinto por SO.
- En curso (subagente): compilación Windows de la PoC si el tiempo alcanza + README/REPORT
  con mediciones y cómo probar en Linux.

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
