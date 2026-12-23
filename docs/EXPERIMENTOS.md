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

### `experiments/webview2-windows-avances` (Windows, multipestaña + suspensión 2026-12-23)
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
- **Pendiente**: descarte completo (destruir/recrear controller) para bajar privada y
  procesos; suspender también las pestañas `--tab` iniciales antes del primer cambio; sin
  arrastrar/reordenar, overflow, favicons ni `WM_DPICHANGED`; falta comparar 1/3/5 pestañas
  contra CEF y validar DRM/login reales. Probar:
  `experiments\webview2-windows\target\release\jupiter-webview2-poc.exe --user-data "$env:TEMP\wv2-ud" --log "$env:TEMP\wv2.log"`
  (mirar `MEM_LEVEL`, `SUSPEND`, `RESUME` en el log; comparar con `--no-suspend`).
- **Lectura**: mejor candidato Windows-lite por distribución/arranque/códecs; la suspensión
  recorta ~15 % WS con 3 pestañas, pero sigue sin bajar de CEF en RAM en reposo (7 vs 5 proc,
  +20 MiB WS) y la privada no baja hasta que se implemente descarte real.

### `experiments/webkitgtk-linux` (Linux, PoC lista para probar 2026-12-23)
- Rama `experiments/webkitgtk-linux` (`e74d2fa`): crate `experiments/webkitgtk-linux/` con
  `webkit2gtk 2.0.2` + `gtk 0.18`, `src/main.rs`, `pages/fixture.html`, `scripts/measure.sh`,
  `scripts/run-linux.sh`, `RESULTADOS-LINUX.md`, `README.md` y `REPORT.md`.
- Incluye ventana WebView, perfil temporal (`--temp-profile`), URL por `--url`, log,
  `--smoke <SEG>`/`--auto-close` (autocierre limpio con `glib::timeout_add_seconds_local_once`),
  y `measure.sh` con `--hw-accel`, `--no-cosmetic`, `--maximized`, `--fullscreen`. Solo
  cosméticos vía `UserScript`; sin bloqueo de red real (`UserContentFilter` no está expuesto
  en el crate 2.0.2). API revisada contra la fuente de `webkit2gtk 2.0.2`/`gtk 0.18.2` y
  sintaxis comprobada con `rustc`/`bash -n`, pero **sin compilar contra GTK/WebKit**.
- **Pendiente de Gabriel en Linux (X270/Mint)**: instalar `build-essential pkg-config
  libgtk-3-dev libwebkit2gtk-4.1-dev` + plugins GStreamer y ejecutar el comando único:
  `cd experiments/webkitgtk-linux && chmod +x scripts/run-linux.sh scripts/measure.sh && ./scripts/run-linux.sh --fixture --label "reposo fixture" --smoke 15 --seconds 10`
  (para YouTube: añade `--url "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --label "YouTube 1080p60" --smoke 25 --seconds 15 --settle 8`).
  `run-linux.sh` compila, ejecuta con timeout/perfil temporal, mide y va rellenando
  `RESULTADOS-LINUX.md` (plantilla con todo «pendiente»).
- **Conclusión previa**: promete distribución ligera vía libs del sistema, H.264/AAC con
  GStreamer y menos peso que CEF, pero DRM/Widevine limitado y el shell CEF Views obligaría a
  rehacer la UI en GTK/otro shell. Criterio de promoción a modo ligero Linux: bajar ≥30 %
  PSS/procesos y aguantar YouTube/webs habituales.
- Nota: WebKitGTK no existe como backend oficial en Windows (solo Linux/WPE).

### `experiments/wry-tauri` (Windows + Linux, avance inicial completado 2026-12-23)
- Rama `experiments/wry-tauri` (`8253f47`), crate `experiments/wry-poc/` con `wry 0.58.2` +
  `tao 0.38.0` (`devtools`), barra HTML + **3 WebViews hijas** (barra + 2 pestañas) en el
  mismo `WebContext`, perfil en `%TEMP%\jupiter-wry-poc-profile`, atajos F5/F12/F6/Ctrl+L/
  Ctrl+1-2/Alt+←→ y `--smoke` para autocierre. README, REPORT y captura en la rama.
- **Windows (medido)**: compila y corre en release; exe **569 856 B (~557 KB)** sin runtime
  WebView2; ventana 27–45 ms, barra lista 371–437 ms, 1.ª carga local 430–521 ms (remota
  `example.com` 734 ms), cierre 25–49 ms sin procesos huérfanos. Memoria con 3 WebViews:
  **415 MB WS / 209 MB privado en 10 procesos** (PoC 20 MB + 8 `msedgewebview2` 385 MB +
  conhost 10 MB); la pestaña oculta con `set_visible(false)` sigue gastando su renderer.
- **Limitaciones**: Linux (`gtk::Fixed` + `build_gtk`, WebKitGTK) escrito pero **no
  compilado/validado**; `wry` no da intercepción de red tipo CEF (adblock requeriría
  `webview2-com` en Windows y WebKitGTK en Linux, dos códigos); sin Widevine en WebView2 y
  WebKitGTK depende de GStreamer; `tao` sin widgets (barra en HTML o toolkit aparte); sin
  descarte de pestañas; atajos/DevTools no probados interactivamente del todo.
- **Recomendación**: no migrar el navegador completo de CEF a wry/Tauri; sí vale como shell
  ligero (~557 KB, arranque ~0,5 s) y, si se sigue, validar Linux, memoria a 10 pestañas y
  `WebResourceRequested`. Prueba en Windows:
  `cmd /c "scripts\build.cmd build --release --manifest-path experiments\wry-poc\Cargo.toml"`
  (`CARGO_BUILD_JOBS=2`) y `experiments\wry-poc\target\release\jupiter-wry-poc.exe [URL] [--smoke]`.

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
