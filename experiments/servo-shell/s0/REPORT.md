# Hito S0 — Entorno, shell mínimo y primera medición (Servo 0.9.0)

> Fecha: 2026-12-19/20 (UTC) · Worktree: `/tmp/opencode/wt-servo` (rama `experiments/servo-shell`,
> sin merge ni push) · Máquina: ThinkPad X270 (Linux Mint 22.2, 4 hilos, 7,6 GiB RAM,
> Intel HD 520 / Skylake, X11) · Ejecutado dentro del laboratorio `experiments/servo-shell`.
>
> **Resultado:** S0 conseguido en esta máquina con dos matices honestos: (1) SpiderMonkey no se
> compiló desde fuente, se usó el archivo estático precompilado oficial que descarga
> `mozjs_sys`; (2) no se hizo un build limpio único desde cero (los tiempos medidos son de los
> intentos reales con caché/workarounds; ver §4). El shell compila, abre página local y HTTP
> `127.0.0.1`, pinta, muestra título, hace scroll, recibe teclado/ratón/rueda reales por
> `xdotool` en Xvfb aislado, y se midieron arranque, procesos, PSS/RSS/privada y CPU.

## 1. Versión de Servo fijada y API encontrada

- Crate de crates.io: **`servo = "=0.9.0"`** (`cargo info servo`, 2026-12-19: versión `0.9.0`
  publicada 2026-12-10T16:54Z, licencia MPL-2.0, `rust-version = 1.88.0`, repo
  `https://github.com/servo/servo`, tag `v0.9.0` = `d3c09dcb1e33f1106af961a2bb2e9db953b1edf8`).
  Es la última versión publicada en crates.io en la fecha y coincide con la release mensual
  v0.9.0 (11-dic-2026) citada en el plan. Se fija con `=` porque la API cambia cada mes
  (riesgo §4.4) y el laboratorio no debe romperse al resolver dependencias.
- Features activas: las **por defecto** del crate `servo 0.9.0`:
  `aws-lc-rs`, `bundled` (`baked-in-resources` + `bundled_freetype`), `clipboard`,
  `default_tooling` (`devtools`), `js_jit`, `multiprocess`, `harfrust`.
  Con ellas se enlazan recursos, FreeType, SQLite y zlib desde crates; **no** se activa
  `media-gstreamer` (se usa `servo-media-dummy`) ni WebGL/WebGPU/WebXR.
- Dependencia JavaScript: `mozjs` 0.28.0 / `mozjs_sys` 153.8.0-0 (SpiderMonkey 153, C++).
  Con `intl`+`jit`, el `build.rs` de `mozjs_sys` intenta descargar primero
  `https://github.com/servo/mozjs/releases/download/mozjs-sys-v153.8.0-0/libmozjs-x86_64-unknown-linux-gnu.tar.gz`
  (~19 MB); solo si falla compila SpiderMonkey desde fuente. En esta máquina la descarga
  funcionó (`target/release/build/mozjs_sys/.../out/libmozjs-x86_64-unknown-linux-gnu.tar.gz`,
  19 MiB) y se compiló `mozjs_sys` sin `clang` ni `libclang`.
- API pública de embedding (leída en `servo-0.9.0/lib.rs`, `servo.rs`, `webview.rs`,
  `webview_delegate.rs`, `examples/winit_minimal.rs` y `tests/`):
  - `ServoBuilder::default().opts(Opts).preferences(Preferences).event_loop_waker(...).build()`
    crea `Servo`; hay que llamar a `Servo::spin_event_loop()` al despertar el event loop del
    anfitrión (trait `EventLoopWaker`) y `Servo::setup_logging()` instala el logger.
  - `WindowRenderingContext::new(display_handle, window_handle, size)` con `winit 0.30` y
    `raw-window-handle` crea el contexto GL/EGL vía surfman. Existen también
    `SoftwareRenderingContext` y `OffscreenRenderingContext`.
  - `WebViewBuilder::new(&servo, rendering_context).url(url).hidpi_scale_factor(...).delegate(...).build()`
    devuelve `WebView`; métodos usados/útiles: `page_title()`, `url()`, `load_status()`,
    `resize`, `paint`, `set_focused`, `notify_input_event(InputEvent)`,
    `notify_scroll_event(Scroll, WebViewPoint)`, `evaluate_javascript(script, callback)`,
    `take_screenshot`.
  - `WebViewDelegate` notifica `notify_url_changed`, `notify_page_title_changed`,
    `notify_load_status_changed` (`LoadStatus::{Started, HeadParsed, Complete, Stopped}`),
    `notify_new_frame_ready`, `show_console_message`, `notify_crashed`, etc.
  - `InputEvent`: `Keyboard(KeyboardEvent)`, `MouseButton(MouseButtonEvent)`,
    `MouseMove(MouseMoveEvent)`, `Wheel(WheelEvent)`, `Ime(ImeEvent)`, etc. `Key::Character`
    en `Keyboard` dispara el `beforeinput`/`input` por defecto (probado con texto real), y
    `InputEvent::Ime(ImeEvent::Commit("motor"))` también inserta texto sin composición previa.
    La rueda es `WheelEvent::new(WheelDelta { x, y, z, mode }, punto, modifiers)`; el signo
    se invierte dentro de Servo (`Scroll::Delta`): `y = -600` en modo píxel desplaza hacia
    abajo.
  - Multiproceso: se activa con `Opts { multiprocess: true, .. }`; el ejecutable debe
    detectar `--content-process <token>` y llamar a `servo::run_content_process(token)`.
    Por defecto `Opts::multiprocess = false` (un solo proceso).
  - Con la feature `aws-lc-rs` hay que instalar el proveedor de rustls antes de crear Servo:
    `rustls::crypto::aws_lc_rs::default_provider().install_default()`.
  - **Cierre limpio**: `ServoInner::drop` envía `Exit` a la constelación y gira el event loop
    hasta `FinishedShuttingDown`. Si el `WebView` guarda un `Rc` al `AppState` que a su vez
    guarda el `WebView` (ciclo típico del delegate), `Servo` nunca se dropea y al salir el
    proceso revienta con SIGSEGV en destructores estáticos de SpiderMonkey
    (`mozilla::detail::MutexImpl::~MutexImpl: pthread_mutex_destroy failed: Device or resource busy`).
    Se corrigió limpiando `webviews` en `ApplicationHandler::exiting`; el proceso sale con
    código 0.
- Decisión para S0: shell propio en `experiments/servo-shell/s0/`, basado en
  `examples/winit_minimal.rs` y con dependencias directas fijadas:
  `winit 0.30.13`, `euclid 0.22.14`, `url 2.5.9`, `rustls 0.23` (`aws-lc-rs`). No se usa
  `servoshell` (no es un crate embebible publicado y arrastra GTK/egui/iconos).

## 2. Entorno comprobado (`scripts/check-env.sh`)

| Elemento | Estado el 2026-12-19 |
|---|---|
| SO / kernel | Linux Mint 22.2 (base Ubuntu 24.04), kernel 7.0.0-44-generic x86_64 |
| Rust | `rustc 1.100.1` / `cargo 1.100.1` en `~/.cargo/bin` (cumple `rust-version 1.88`) |
| C/C++ | `gcc`/`g++` 13.3.0 (Ubuntu), `make` 4.3, `ar` 2.42; **`clang`/`clang++` ausentes**; solo `libclang-cpp.so.18.1`, **no** `libclang.so` utilizable por bindgen |
| CMake/Ninja/Python | cmake 4.5.1 y ninja 1.13.2 (env mamba `rust-build`), Python 3.12.3, pkg-config 0.29.2 |
| Librerías dev (`pkg-config`) | **faltan** fontconfig, freetype2, glib/gtk3, gstreamer-1.0, libxml-2.0, x11, xcb, egl, gl, wayland-client, sqlite3, zlib; **sí** openssl 4.1.1 por `.pc` |
| Cabeceras clave | faltan `/usr/include/X11/Xlib.h`, `fontconfig/fontconfig.h`, `GL/gl.h`, `EGL/egl.h`, `sqlite3.h` |
| Librerías runtime | presentes `libfontconfig.so.1`, `libfreetype.so.6`, `libGL.so.1`, `libEGL.so.1`, `libX11.so.6`, `libxcb.so.1`, `libgstreamer-1.0.so.0` |
| GPU / display | display real `:0.0` con Intel HD 520 (Mesa 25.2.8, GL 4.6); `Xvfb` y `xdotool` disponibles; Xvfb aislado verificado con GLX/llvmpipe (GL 4.5) |
| Disco | `/` (incluye `/tmp` y `$HOME`): 228G totales, 44–49G libres durante la prueba (78–81 % usado); `target/` del proyecto ocupa 3,7G |
| Memoria / CPU | 7,6 GiB RAM (~4–5 GiB disponibles), 4 hilos |
| Red | crates.io API/`cargo search`/`cargo info` OK (web 403), GitHub/raw 200, release de mozjs 200 |
| `servo`/`servoshell` instalados | ninguno; solo toolchain Rust |
| `sudo` | requiere contraseña (`sudo -n` falla): **no se instaló ningún paquete del sistema** |

Bloqueos de entorno y mitigaciones reales (todas dentro de `scripts/build.sh` y sin tocar el
sistema):

1. **Sin `-dev` de fontconfig**: no se puede usar `RUST_FONTCONFIG_DLOPEN=1` porque
   `yeslogic-fontconfig-sys` con la feature `dlopen` oculta los símbolos `Fc*` que
   `servo-fonts` importa directamente (error E0432 en `servo-fonts`). Se crea un sysroot local
   `target/s0-sysroot/` con un `fontconfig.pc` mínimo (`Libs: -L.../lib -lfontconfig`) y un
   symlink `libfontconfig.so -> /lib/x86_64-linux-gnu/libfontconfig.so.1`, exportando
   `PKG_CONFIG_PATH`/`LIBRARY_PATH`. El enlace final usa `libfontconfig.so.1` real del sistema.
   La creación del symlink/`.pc` es **idempotente**: si se recreaba el symlink en cada build,
   cambiaba el mtime de `target/s0-sysroot/lib`, `yeslogic-fontconfig-sys` registraba
   `rerun-if-changed` sobre ese directorio y se recompilaba todo `servo-*` (5–8 min extra).
2. **`freetype-sys 0.23.0`**: su `build.rs` incluye `"libz-sys/src/zlib"` (ruta que no existe
   dentro del crate publicado) y al compilar libpng bundled falla con
   `libpng/pngstruct.h:30:10: fatal error: zlib.h: No such file or directory`. Se exporta
   `CPATH`/`CFLAGS` con `.../libz-sys-1.1.33/src/zlib` que ya está en el registro de Cargo.
3. **Sin clang/libclang**: no se puede compilar SpiderMonkey desde fuente
   (`MOZJS_FROM_SOURCE=1`) porque faltan `clang`/`clang++` y `libclang.so` para bindgen. Se
   usó el archivo precompilado de `mozjs_sys` (descargado automáticamente por su `build.rs`);
   el resto de C/C++ (FreeType/libpng, SQLite, aws-lc) compila con `gcc/g++` 13 + cmake/make.

## 3. Proyecto y scripts reproducibles (`experiments/servo-shell/s0/`)

- `Cargo.toml` + `Cargo.lock` (830 paquetes): binario `servo-s0-shell`, `servo = "=0.9.0"`,
  workspace aislado (no interfiere con el `jupiter-rs` raíz).
- `src/main.rs`: shell winit + Servo:
  - args: `<url-o-ruta> [--width N] [--height N] [--multiprocess]
    [--exit-after-seconds N] [--post-load-js SCRIPT] [--self-test]`;
  - convierte rutas locales a `file://`; acepta `http://`, `https://`, `file://`, `data:`;
  - reenvía `KeyboardInput`, `Ime::Commit`, `CursorMoved`, `MouseInput`, `MouseWheel` y
    `ModifiersChanged` a `WebView::notify_input_event`; reenvía `Resized` y pinta en
    `RedrawRequested`;
  - emite por stdout `S0_EVENT process_start|window_ready|url|title|load|crash`,
    `S0_CONSOLE`, `S0_EVAL`, `S0_SELFTEST` (flush por línea) para medir sin CDP;
  - `--self-test`: tras `load Complete` enfoca `#q` por JS, envía rueda `-600 px` e
    `ImeEvent::Commit("motor")` por la API, espera 800 ms, evalúa un snapshot JSON y sale;
  - `--multiprocess`: activa `Opts.multiprocess` y atiende `--content-process <token>`
    con `servo::run_content_process`;
  - `exiting()` rompe el ciclo `AppState ↔ WebView` para que `Servo` se destruya y el proceso
    salga limpio (código 0).
- `pages/s0-fixture.html`: página con `<input id="q">`, botón, 2600 px de scroll y listeners
  que actualizan `document.title` (`scroll=`, `input=`, `clicks=`) y `window.__s0Clicks`.
- `scripts/check-env.sh`: diagnóstico de entorno sin instalar nada.
- `scripts/build.sh`: release con `--locked`, `CARGO_BUILD_JOBS` (2 por defecto), workarounds
  de zlib/fontconfig, `timeout --kill-after` y `/usr/bin/time -v` en log.
- `scripts/measure.py`: árbol de procesos por `/proc`; PSS/RSS/privada (% de `smaps_rollup`),
  CPU % de un núcleo por delta de ticks (`utime+stime`) de `/proc/<pid>/stat`; salida JSON.
- `scripts/smoke.py`: escenarios `local`, `http` y `selftest` en Xvfb aislado (display propio,
  `HOME`/`XDG_*` temporales, `LIBGL_ALWAYS_SOFTWARE=1`, limpieza de grupo de procesos y
  Xvfb/HTTP server); mide arranque `spawn -> S0_EVENT load Complete`, espera 2 s, mide
  4 s en reposo, y luego usa `xdotool` para clic en input, tecleo `hola`, clic en botón y
  rueda (5 clics abajo) dentro del Xvfb; guarda resultados en `results/`.

## 4. Build: comandos, incidencias y tiempos reales

Entorno base de todos los comandos:

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
cd experiments/servo-shell/s0
cargo info servo            # 0.9.0 publicada 2026-12-10
cargo fetch                 # descargó ~1,3G adicionales al registro (mozjs_sys etc.)
```

Intentos reales (todos en `--release`, `CARGO_BUILD_JOBS=2`; `scripts/build.sh` usa además
`RUST_FONTCONFIG` shim, `CPATH` de libz-sys y `--locked`):

| Intento | Qué se ejecutó | Resultado | Tiempo pared | RSS máx |
|---|---|---|---:|---:|
| 1 | `timeout 1800 cargo build --release --locked` con `RUST_FONTCONFIG_DLOPEN=1` | falla `freetype-sys`: falta `zlib.h` | 6:24.52 | 444 476 kB |
| 2 | `BUILD_TIMEOUT_SECS=2400 ./scripts/build.sh` (zlib resuelto, aún `DLOPEN=1`) | falla `servo-fonts`: imports `fontconfig_sys::Fc*` (E0432) | 16:12.57 | 2 104 380 kB |
| 3 | `scripts/build.sh` (sin DLOPEN, shim fontconfig) | compila todo el árbol y falla en nuestro bin: `no method named clone ... &mut Waker` | 13:00.34 | 3 826 324 kB |
| 4 | `BUILD_TIMEOUT_SECS=1500 ./scripts/build.sh` tras corregir a `clone_box()` | falla bin: falta `use servo::EventLoopWaker` | 8:16.19 | 3 896 296 kB |
| 5 | `BUILD_TIMEOUT_SECS=600 ./scripts/build.sh` tras importar el trait | **éxito**, primer binario; después se detectó SIGSEGV al salir y se corrigió | 7:39.96 | 3 720 496 kB |
| 6 | `BUILD_TIMEOUT_SECS=900 ./scripts/build.sh` (tras `exiting()`, shim idempotente) | **éxito** | 5:54.24 | 3 988 684 kB |
| 7 | `BUILD_TIMEOUT_SECS=300 ./scripts/build.sh` tras editar `main.rs` | **éxito** solo bin+link | 0:09.87 | 994 020 kB |
| 8 | `BUILD_TIMEOUT_SECS=60 ./scripts/build.sh` sin cambios | **éxito** `Fresh` | 0:01.95 | 132 776 kB |

Hubo además dos ejecuciones cortadas por `timeout` de 5 min mientras se depuraba la
invalidación de fingerprints de fontconfig; no se cuentan como builds completos. **No se hizo
un build limpio único desde cero** (`cargo clean` + build): los tiempos anteriores incluyen
caché y reconstrucciones provocadas por los workarounds. Suma de reloj de los intentos
completos hasta el primer binario funcional: ≈1 h 07 min (incluye 3 fallos, 2 reconstrucciones
por workaround y 2 cortes); con el árbol de dependencias ya compilado, un cambio de `main.rs`
tarda ~10 s y un no-op ~2 s. El build usa el archivo estático precompilado de SpiderMonkey
(`MOZJS_FROM_SOURCE=1` no se probó; haría falta clang/libclang).

Errores literales relevantes:

```
error: failed to run custom build command for `freetype-sys v0.23.0`
libpng/pngstruct.h:30:10: fatal error: zlib.h: No such file or directory
error occurred in cc-rs: ... "-I" "libz-sys/src/zlib" ... "-c" "libpng/pngwutil.c"
```

```
error[E0432]: unresolved imports `fontconfig_sys::FcConfigGetCurrent`, ...
  --> servo-fonts-0.9.0/platform/freetype/font_list.rs:16:14
error: could not compile `servo-fonts` (lib) due to 1 previous error
```

```
error[E0599]: no method named `clone` found for mutable reference `&mut Waker`
error[E0599]: no method named `clone_box` found for mutable reference `&mut Waker`
  (solucionado importando `servo::EventLoopWaker`)
```

```
mozilla::detail::MutexImpl::~MutexImpl: pthread_mutex_destroy failed: Device or resource busy
exit_code: -11  (SIGSEGV al salir; resuelto con ApplicationHandler::exiting + clear webviews)
```

Binario final (`target/release/servo-s0-shell`): **159 934 864 bytes (152,5 MiB)**, ELF
64-bit PIE x86-64, **not stripped**, SHA-256
`14c7e4365dba060db6fd95618ecb45f95a6902e568e6e6e6d5baa0109b93a835`.
`ldd` solo enlaza `libstdc++`, `libfontconfig.so.1`, `libfreetype.so.6` (transitiva), `libc`,
`libm`, `libgcc_s`; X11/GL/EGL/GLX se cargan dinámicamente (`dlopen` de winit/surfman).
`target/` ocupa 3,7G.

## 5. Ejecución y mediciones reales

Comandos finales reproducibles (todos con Xvfb aislado, sin quedarse procesos colgados):

```bash
cd experiments/servo-shell/s0
python3 scripts/smoke.py --scenario all --out-dir results
python3 scripts/smoke.py --scenario local --multiprocess --out-dir results
```

### 5.1 Arranque, memoria y CPU en reposo (Xvfb 1280×800, llvmpipe, ventana 1024×768)

Medición con `scripts/measure.py`: ventana de 4,014–4,015 s tras 2 s de espera post-carga,
suma de todos los procesos descendientes, CPU en % de 1 núcleo; página fixture cargada sin
foco al medir (reposo). Resultados en `results/*.metrics.json` / `results/*.result.json`.

| Escenario | Procesos | Hilos | PSS | RSS sumado | Privada | Compartida limpia | CPU (% 1 núcleo) | Arranque (spawn → load Complete) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Local `file://.../s0-fixture.html` | 1 | 47 | **235,62 MiB** | 262,93 MiB | 215,58 MiB | 47,35 MiB | **4,73 %** | 0,187 s (window_ready 0,144 s) |
| HTTP `http://127.0.0.1:<puerto>/s0-fixture.html` | 1 | 47 | **236,37 MiB** | 263,67 MiB | 216,34 MiB | 47,33 MiB | **3,24 %** | 0,190 s (window_ready 0,138 s) |
| Local `--multiprocess` (browser + content) | 2 | 54 | **241,60 MiB** | 288,55 MiB | 205,62 MiB | 82,93 MiB | **4,73 %** | 0,197 s (window_ready 0,144 s) |

Desglose multiproceso: proceso raíz 39 hilos / 195,32 MiB PSS / 167,61 MiB privada;
`--content-process /tmp/.tmp.../socket` 15 hilos / 46,28 MiB PSS / 38,01 MiB privada.
Variación observada de CPU en reposo entre ejecuciones repetidas de la misma fixture en Xvfb:
≈3,0–5,7 % de un núcleo (software llvmpipe; el cursor/repintados en Xvfb ya pesan en la línea
base CEF). La página no anima contenido; el arranque de S0 capturó 0,13–0,14 s hasta
ventana y 0,18–0,20 s hasta `LoadStatus::Complete`.

### 5.2 Pruebas funcionales reales (`results/*.result.json`; logs locales `results/*.log`, ignorados por `.gitignore`)

- **Local (`file://`) y HTTP (`127.0.0.1`)**: `WebView` carga la página, `notify_url_changed`
  reporta la URL, `notify_page_title_changed` reporta `S0 fixture cargada` y los cambios de
  título (`S0 scroll=0 input= clicks=0 load`), `LoadStatus` pasa por `HeadParsed` → `Complete`.
  `evaluate_javascript` devuelve el snapshot inicial (`scrollY=0`, `input=""`, `clicks=0`)
  y las coordenadas reales de input/botón.
- **Entrada real con `xdotool` dentro del Xvfb** (ambos escenarios, mismo resultado):
  clic en el input → `type --delay 60 hola` → título/estado `input=hola`; clic en el botón →
  `clicks=1`; 5 clics de rueda hacia abajo → `scrollY` avanza hasta **760** (`scroll=760
  input=hola clicks=1`). Eventos reales de teclado (`key:h`, `key:o`, `key:l`, `key:a`),
  `input`, `click`, `wheel` y `scroll` registrados por la página. Salida del proceso: **0**.
- **Self-test sintético vía API de Servo** (`--self-test`, sin xdotool): enfoca `#q` por JS,
  envía `InputEvent::Wheel` (-600 px) e `ImeEvent::Commit("motor")`; snapshot final:
  `{"title":"S0 scroll=0 input=motor clicks=0 input","url":"file://...","scrollY":600,
  "input":"motor","clicks":0}` (`scrollY=600` tras el scroll; el título se actualizó después
  a `scroll=600 input=motor`). Salida del proceso: **0**.
- **Multiproceso**: la raíz lanza `servo-s0-shell --content-process /tmp/.tmp.../socket`;
  ambas entradas (teclado/ratón/rueda) funcionan igual, 2 procesos, salida 0 y **0 procesos
  huérfanos** al cerrar.
- **Limpieza**: tras todas las ejecuciones no quedan `servo-s0-shell` ni `Xvfb` del
  laboratorio; `scripts/smoke.py` usa display libre, `start_new_session` y mata el grupo de
  procesos en `finally`.

### 5.3 Comparación honesta con la línea base CEF (misma máquina, Xvfb)

Línea base de `docs/BENCHMARK.md` (Linux/Xvfb ThinkPad X270, CEF 158.1.1, nueva pestaña):
6 procesos, ~430–480 MiB PSS / ~314–333 MiB privada, 0,5–4 % de un núcleo.

Servo 0.9.0 S0 (esta medición): 1 proceso (2 con `--multiprocess`), **~236 MiB PSS**
(−45…−51 % frente a CEF), **~216 MiB privada** (−31…−35 %), **~3,2–4,7 % CPU** en Xvfb
(llvmpipe). La puerta orientativa de ≥30 % menos PSS/privada y menos procesos se cumple en
esta primera foto, **pero no es todavía comparable 1:1**: CEF se midió con su multiproceso y
pestaña nueva, Servo aquí es un shell mínimo sin medios/GStreamer/WebGL, con una fixture
local/HTTP de 1024×768 y render software llvmpipe, y CEF no se volvió a medir en esta sesión.
No se promociona nada a motor principal; es una base S0 reproducible.

## 6. Bloqueos exactos y siguiente paso

Bloqueos que siguen abiertos (no bloquean S0 en esta máquina, sí para reproducir sin
workarounds o compilar SpiderMonkey desde fuente):

1. **Faltan `clang`/`clang++` y `libclang.so`** (`dpkg -l` solo tiene `libclang-cpp18`;
   `ldconfig` no ve `libclang`), y no hay `sudo` sin contraseña. Por tanto **no se compiló
   SpiderMonkey desde fuente**; `mozjs_sys` usó el archivo precompilado oficial de GitHub
   Releases. En una máquina con clang/libclang se puede forzar `MOZJS_FROM_SOURCE=1
   ./scripts/build.sh` para validar el toolchain C++ completo, pero es un build largo y no se
   ejecutó aquí.
2. **No hay `-dev` del sistema** (fontconfig, X11/EGL/GL, etc.) y no se instalaron paquetes;
   el build depende de los workarounds locales de `scripts/build.sh` (shim `fontconfig.pc` +
   symlink en `target/s0-sysroot`, `CPATH` a `libz-sys`). En Ubuntu/Debian con
   `libfontconfig1-dev libfreetype-dev libx11-dev libegl1-mesa-dev libgl1-mesa-dev` se podría
   compilar sin shim.
3. **Falta medir un build limpio único** (`cargo clean && ./scripts/build.sh`) para tener un
   tiempo de compilación reproducible de cero; los tiempos de §4 son reales pero con caché,
   reintentos y correcciones de workarounds. El primer build de cero probablemente ronde
   decenas de minutos y varios GiB de `target/` (aquí `target`=3,7G, RSS máx observado
   ~3,99 GB durante `servo-script`/`servo`).
4. Pendientes de S1+ (fuera de S0): pestañas/navegación real, matriz de compatibilidad,
   medios/GPU, DevTools/CDP (la feature `devtools` está compilada pero no se abrió servidor),
   y medir CPU/1080p con display real frente a Xvfb.

**Siguiente paso concreto para terminar/cerrar S0 formalmente:** en una máquina con
`clang`+`libclang` (o instalando los `-dev` con permisos) ejecutar
`cargo clean && ./scripts/build.sh` para registrar el tiempo de build limpio y, si se quiere
cerrar la casilla “toolchain C++ de SpiderMonkey”, `MOZJS_FROM_SOURCE=1 ./scripts/build.sh`;
después pasar a **S1** (varias pestañas/ventanas, atrás/adelante/recargar, barra de dirección,
teclado/scroll y páginas internas) usando este mismo `s0/` como base. En esta máquina el
objetivo S0 queda operativo y medido con las salvedades indicadas.
