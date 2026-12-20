# Laboratorio Servo (`experiments/servo-shell`)

> Rama experimental, **no se mergea a `master`**. Plan general: [`docs/PLAN-RAMAS.md`](../../docs/PLAN-RAMAS.md).
> Estado: **2026-12-19 — S0 completado con salvedades** (shell mínimo + medición real en
> [`s0/REPORT.md`](s0/REPORT.md); sin integración con la UI de `master` todavía).

## Objetivo

Probar un backend de motor **Servo** en Rust sin frenar el Jupiter principal (CEF/Chromium) ni
prometer compatibilidad que todavía no tiene. Sirve para:

- medir de verdad cuánta RAM/CPU/arranque/tamaño ahorra un shell Rust + Servo frente a CEF;
- preparar la capa de motor agnóstica y reutilizar el núcleo Rust (config, sesión, historial,
  marcadores, Escudos con `adblock-rust`, Memory Saver/`page_state`, páginas internas);
- aprender qué le falta a Servo para nuestras webs críticas.

## Contexto (dic-2026)

- **Servo está activo**: `servo/servo`, releases mensuales (v0.7 oct, v0.8 nov, **v0.9.0
  11-dic-2026**); mejoras recientes de Embedding API/WebDriver, Google Docs ya carga.
- **Verso archivado** (oct-2025): no se usa como base; sus aportes están en Servo.
- Servo **no es 100 % Rust**: SpiderMonkey (JS) es C++; códecs/GPU/drivers son del sistema.
- Servo tiene política upstream **“No AI”** para contribuciones; usar Servo como dependencia
  es otra cosa, pero no mandar parches generados por IA a su repo.
- Otros activos para seguir, no integrar aún: Blitz (HTML/CSS Rust), Nova (JS Rust),
  Ladybird (navegador independiente).

## Línea base a batir (CEF actual)

| Escenario CEF | Procesos | Memoria | CPU | Fuente |
|---|---:|---:|---:|---|
| Linux/Xvfb nueva pestaña (reposo) | 6 | ~430–480 MiB PSS / ~314–333 privada | 0,5–4 % de 1 núcleo* | `docs/BENCHMARK.md` |
| Windows/Victus nueva pestaña (reposo) | 5 | ~293–320 MB WS / 184–217 privada | 0,02 de un núcleo | `docs/BENCHMARK.md` |
| DevTools abierto (CEF) | +1 | +~120–186 MiB PSS | — | `docs/BENCHMARK.md` |

\* En Xvfb el cursor parpadeante del buscador de la nueva pestaña pesa varios puntos; la
página Juegos en reposo midió 0,5–0,6 %. No comparar CPU Xvfb con display real.

Objetivo orientativo de la puerta a “modo ligero”: **≥30 % menos RAM/PSS y procesos** que CEF
en la misma máquina, sin empeorar CPU/1080p, y pasar la matriz de webs de lectura/docs.

## Hallazgos S0 (2026-12-19)

- **Versión fijada:** crate `servo = "=0.9.0"` (publicado 2026-12-10, `rust-version = 1.88`,
  tag `v0.9.0`) con sus features por defecto (`aws-lc-rs`, `bundled`, `clipboard`, `devtools`,
  `js_jit`, `multiprocess`, `harfrust`; sin `media-gstreamer`). Dependencia JS:
  `mozjs 0.28.0` / `mozjs_sys 153.8.0-0`.
- **API de embedding (lo aprendido):** `ServoBuilder` + `EventLoopWaker` +
  `spin_event_loop()`; `WindowRenderingContext::new(display_handle, window_handle, size)` con
  `winit 0.30`; `WebViewBuilder::new(&servo, rc).url(url).hidpi_scale_factor(...).delegate(...)`;
  `WebView::notify_input_event(InputEvent)` con `Keyboard`, `MouseMove`, `MouseButton`, `Wheel`
  e `Ime` (`ImeEvent::Commit` inserta texto; `Key::Character` también dispara `input`),
  `notify_scroll_event`, `evaluate_javascript`, `page_title()`, `url()`, `load_status()`.
  `WebViewDelegate` notifica URL, título, `LoadStatus` y frames nuevos. Multiproceso =
  `Opts.multiprocess = true` + despachar `--content-process <token>` llamando a
  `servo::run_content_process(token)`. **Cierre limpio:** hay que romper el ciclo
  `AppState ↔ WebViewDelegate` (limpiando `webviews` en `ApplicationHandler::exiting`) para
  que `ServoInner::drop` se ejecute; si no, al salir el proceso da SIGSEGV en destructores de
  SpiderMonkey.
- **Build en esta máquina:** factible sin instalar paquetes del sistema, pero con workarounds
  en `s0/scripts/build.sh`: (1) `mozjs_sys` descarga su archivo estático precompilado oficial
  de GitHub Releases (~19 MB) y **no** hace falta clang/libclang; (2) `freetype-sys 0.23.0`
  busca mal `zlib.h`, se resuelve con `CPATH`/`CFLAGS` al `libz-sys` del registro;
  (3) sin `libfontconfig-dev`, se crea un `fontconfig.pc` + symlink local idempotente en
  `target/s0-sysroot/` (NO usar `RUST_FONTCONFIG_DLOPEN=1`: rompe `servo-fonts`). Binario
  release: **159 934 864 bytes (~152,5 MiB)**, no stripped; incremental ~10 s, no-op ~2 s.
  No se midió un build limpio único desde cero ni se compiló SpiderMonkey desde fuente
  (faltan `clang`/`libclang` y `sudo` sin contraseña); los tiempos reales de los intentos
  están en `s0/REPORT.md`.
- **Primera medición (Xvfb aislado 1280×800, llvmpipe, ventana 1024×768, fixture estática):**
  `file://` y `http://127.0.0.1` cargan en ~0,18–0,20 s (`Load Complete`), **1 proceso / 47
  hilos, ~236 MiB PSS, ~216 MiB privada** (RSS sumado ~264 MiB), CPU en reposo **3,2–4,7 % de
  1 núcleo**; con `--multiprocess`: **2 procesos / 54 hilos, ~242 MiB PSS, ~206 MiB privada**.
  Título, scroll (rueda `xdotool` hasta 760 px), entrada real (`hola`), clic en botón
  (`clicks=1`) y el self-test sintético (rueda + IME `motor`, `scrollY=600`) funcionan; salida
  código 0 y sin procesos huérfanos. Frente a CEF en la misma máquina/Xvfb (6 procesos,
  ~430–480 MiB PSS) es una base prometedora, pero **no comparable 1:1 todavía** (shell mínimo,
  sin medios/WebGL, render software; CEF no se re-midió en esta sesión).
- Detalle completo, comandos, errores literales y tablas: [`s0/REPORT.md`](s0/REPORT.md);
  resumen numérico en [`docs/BENCHMARK.md`](../../docs/BENCHMARK.md#servo-090-embebido--s0-linuxxvfb-2026-12-19-experimental).

## Hitos

- [x] **S0 — Entorno y shell mínimo (Linux)** — *2026-12-19, completado con salvedades*
  - Compilar Servo 0.9.x embebido y documentar build/versión: hecho con `servo = "=0.9.0"` y
    el archivo estático precompilado oficial de `mozjs_sys` (SpiderMonkey desde fuente no
    ejercitado en este portátil sin clang/libclang).
  - Abrir ventana con página local y HTTP (`127.0.0.1`), título/scroll/entrada básica: hecho
    y verificado con `xdotool` real en Xvfb aislado y con `--self-test` de la API.
  - Medir tiempo de build (intentos reales; falta build limpio único), tamaño binario,
    arranque, procesos, PSS/privada y CPU en reposo: hecho en `s0/REPORT.md` y
    `docs/BENCHMARK.md`.
  - Salida: `s0/Cargo.toml`, `s0/Cargo.lock`, `s0/src/main.rs`, `s0/pages/s0-fixture.html`,
    `s0/scripts/{check-env,build}.sh`, `s0/scripts/{measure,smoke}.py`, `s0/results/*.json`
    y `s0/REPORT.md`.
- [ ] **S1 — Navegación**
  - Varias pestañas/ventanas, atrás/adelante/recargar, barra de dirección, teclado/scroll,
    páginas internas `data:` o locales; medir 1 y 3 pestañas.
- [ ] **S2 — Núcleo Rust compartido**
  - Interfaz de motor (`EngineBackend`) fuera de CEF y backend Servo.
  - Reutilizar `config`, `session`, `history`, `bookmarks`, `shields` (`adblock-rust`),
    `page_state`, `page_theme`, paleta y juegos.
- [ ] **S3 — Matriz de compatibilidad**
  - Local, Wikipedia, GitHub, Hacker News, Google Docs, YouTube 1080p, formularios/login.
  - Registrar fallos y causa (CSS/JS/red/medios); sin esta matriz no hay promoción.
- [ ] **S4 — Medios/GPU**
  - GStreamer/FFmpeg/VA-API en Linux; Media Foundation/DXVA en Windows; H.264/AAC;
    DRM/Widevine (probablemente fuera de alcance). Evaluar modo ligero vs aspiraciones.

## Diseño previsto

- **No** reescribir la UI nativa de `master` todavía: primero aislar lógica y medir.
- Shell del lab: ventana mínima (winit + egui/Slint/GTK o shell de Servo) y más adelante
  evaluar tema oscuro/tarjetas; el spike `experiments/egui-shell` dejó claro que OSR software
  con CEF es caro, pero aquí no habría CEF.
- Núcleo compartido en Rust; datos de usuario en `<data_dir>` (`config.txt`, `history.txt`,
  `bookmarks.txt`, `lists-v2.txt`/`shields`) con los mismos formatos documentados.
- Medición y pruebas con el protocolo de `docs/PLAN-RAMAS.md` §6 (Xvfb aislado para UI).

## Riesgos / límites

- Compatibilidad web real (Blink/V8 es el estándar de facto), DRM/Widevine, códecs,
  YouTube, DevTools/CDP limitado, accesibilidad/IME, sandbox multiproceso.
- Extensiones Chrome siguen siendo imposibles (igual que en CEF 158).
- Cambios de API mensuales de Servo → fijar versión y mantener el backend aislado.
- En el ThinkPad X270 de laboratorio faltan `-dev` del sistema y `clang`/`libclang`: el build
  depende de los workarounds de `s0/scripts/build.sh` y del `mozjs_sys` precompilado. Medir un
  build limpio y `MOZJS_FROM_SOURCE=1` queda pendiente para una máquina/CI con toolchain C++
  completa.
- No se compila/probará en Windows hasta que Linux S0–S1 estén estables.

## Bitácora

- **2026-12-19**: rama creada desde `docs/plan-ramas-servo`; plan y línea base definidos.
  Próximo paso: S0 (entorno Servo 0.9.x + shell mínimo + primera medición).
- **2026-12-19/20 — S0 ejecutado:** `servo = "=0.9.0"` fijado; shell winit+Servo mínimo en
  `s0/` con página local/HTTP, título, teclado/IME/ratón/rueda, `--multiprocess`,
  `--self-test` y scripts reproducibles. Build release viable con gcc 13/cmake/make y
  workarounds locales (mozjs precompilado, shim fontconfig, `CPATH` libz-sys); binario
  152,5 MiB. Medido en Xvfb aislado: 1 proceso / ~236 MiB PSS / ~216 MiB privada / 3–5 % CPU
  en reposo (2 procesos / ~242 MiB PSS con multiproceso), arranque ~0,19 s; entrada real,
  clic y scroll verificados; salida limpia sin procesos huérfanos. S0 marcado `[x]` con
  salvedades (sin compilar SpiderMonkey desde fuente ni build limpio único; siguientes pasos
  concretos en `s0/REPORT.md` §6). Siguiente hito: **S1 — Navegación**.
