# Build limpio S0 con toolchain C++ del sistema y prueba de `MOZJS_FROM_SOURCE=1`

> Fecha: **2026-12-20 (UTC)** · Worktree: `/tmp/opencode/wt-servo-clean`
> (rama `experiments/servo-clean-build-gabriel-linux`, sin merge ni push) · Máquina: ThinkPad
> X270 (Linux Mint 22.2 / Ubuntu 24.04, x86_64, 4 hilos, 7,6 GiB RAM, Intel HD 520, X11).
>
> **Resultado:**
> 1. **Build limpio normal de S0: SÍ funciona** con clang/clang++ 18.1.3 + libclang 18 +
>    cabeceras `-dev` del sistema, **sin** shim de fontconfig, **sin** `CPATH`/`CFLAGS` de
>    libz-sys y **sin** `RUST_FONTCONFIG_DLOPEN`, partiendo de un `target/` vacío y con
>    `cargo build --release --locked` directo (`CARGO_BUILD_JOBS=2`). Tiempo pared real:
>    **25:13.36** (1513,36 s), binario release **159 773 272 bytes (152,37 MiB)**, smoke local
>    en Xvfb aislado OK (código 0, 0 huérfanos). Único ajuste de entorno: usar el
>    `pkg-config` del sistema (`PKG_CONFIG=/usr/bin/pkg-config`) porque el wrapper de
>    `pkg-config` de mamba en `PATH` no busca `/usr/lib/x86_64-linux-gnu/pkgconfig`.
> 2. **`MOZJS_FROM_SOURCE=1`: bloqueado por versión de clang**, no por el entorno C++ ni por
>    falta de librerías: SpiderMonkey 153 exige **clang/llvm ≥ 19.0** y el `clang` instalado
>    es **18.1.3**. El build falla en **4,18 s** (`rc=101`) con
>    `ERROR: Only clang/llvm 19.0 or newer is supported (found version 18.1.3).` antes de
>    compilar SpiderMonkey. En apt hay candidato `clang-19`/`llvm-19-dev`/`libclang-19-dev`
>    19.1.1, pero no están instalados y `sudo -n` pide contraseña. Se sigue usando el
>    archivo estático precompilado oficial de `mozjs_sys` (19 042 151 bytes).

## 1. Entorno comprobado

| Elemento | Valor |
|---|---|
| SO / kernel | Linux Mint 22.2 (base Ubuntu 24.04), x86_64, 4 hilos, 7,6 GiB RAM |
| Rust | `rustc 1.100.1` / `cargo 1.100.1` (`~/.cargo/bin`) |
| C/C++ | `/usr/bin/clang` y `/usr/bin/clang++` **18.1.3** (Ubuntu clang 18.1.3) |
| `libclang` | `/usr/lib/llvm-18/lib/libclang.so` → `libclang-18.so.18` (32 MiB), `LIBCLANG_PATH=/usr/lib/llvm-18/lib` |
| CMake/Ninja | cmake 4.5.1 (mamba `rust-build`), ninja 1.13.2 |
| `pkg-config` | En `PATH` gana el wrapper de mamba 0.29.2 (solo busca bajo el prefijo mamba); el del sistema es `/usr/bin/pkg-config` (pkgconf 1.8.1) y ve `fontconfig` 2.15.0 y `freetype2` 26.1.20 |
| Paquetes `-dev` | `libfontconfig-dev` 2.15.0, `libfreetype-dev` 2.13.2, `zlib1g-dev` 1.3, `libsqlite3-dev`, `libx11-dev`, `libxcb*-dev`, `libegl1-mesa-dev`, `libgl1-mesa-dev`, `libwayland-dev`, `libclang-dev` 18, `llvm-18-dev`, `cmake`, `ninja-build` |
| GPU/display | Xvfb disponible; smoke con `LIBGL_ALWAYS_SOFTWARE=1` (llvmpipe) |
| `sudo` | `sudo -n true` falla (pide contraseña) → no se instaló `clang-19` |

## 2. Qué fuerzan los `build.rs`/scripts y por qué se llegó a esta variante

- `s0/scripts/build.sh` y `s1/scripts/build.sh` **sí** exportan los workarounds históricos
  (shim `fontconfig.pc` + symlink en `target/s0-sysroot`, `CPATH`/`CFLAGS` al `zlib.h` de
  `libz-sys`, `unset RUST_FONTCONFIG_DLOPEN`). Por eso el build limpio **no** usa esos
  scripts: `clean-build/scripts/build-clean.sh` llama a `cargo build --release --locked`
  directamente bajo `env -i` con solo `HOME`, `PATH`, `LANG`, `CC=clang`, `CXX=clang++`,
  `LIBCLANG_PATH=/usr/lib/llvm-18/lib`, `CARGO_BUILD_JOBS`, `CARGO_TARGET_DIR`,
  `CARGO_NET_RETRY` y, en la variante mínima, `PKG_CONFIG=/usr/bin/pkg-config`.
- `yeslogic-fontconfig-sys 6.0.2` (`build.rs`) hace `pkg_config::find_library("fontconfig")`
  y falla si el `pkg-config` de `PATH` no encuentra `fontconfig.pc`. El wrapper
  `/home/gabriel/.local/share/mamba/envs/rust-build/bin/pkg-config` construye su
  `PKG_CONFIG_LIBDIR` con `/usr/lib/pkgconfig:/usr/share/pkgconfig` pero **no** incluye
  `/usr/lib/x86_64-linux-gnu/pkgconfig` (donde están `fontconfig.pc` y `freetype2.pc`).
  Por eso el entorno literal con `PATH` de mamba falla; la variante mínima es apuntar al
  `pkg-config` del sistema, sin shim ni `.pc` propio.
- `freetype-sys 0.23.0` sigue incluyendo la ruta inexistente `libz-sys/src/zlib` para
  libpng, pero ya **no hace falta workaround**: `libpng` encuentra `/usr/include/zlib.h`
  (`zlib1g-dev`) en el include path del sistema al compilar con `clang`.
- `mozjs_sys 153.8.0-0` (`build.rs`): `MOZJS_FROM_SOURCE` (con cualquier valor, no solo `1`)
  fuerza `build_spidermonkey` desde fuente; también `MOZJS_CREATE_ARCHIVE` o desactivar
  `intl`/`jit`/`jitspew`. `servo` usa los defaults de `mozjs` (`jit`, `libz-sys`, `intl`),
  así que sin `MOZJS_FROM_SOURCE` intenta primero el archivo precompilado oficial de GitHub
  Releases (descargado: 19 042 151 bytes) y solo compila desde fuente si falla la descarga.
  No hay feature Cargo adicional necesaria para forzarlo: basta `MOZJS_FROM_SOURCE=1`.
- El chequeo que bloquea SpiderMonkey está en
  `mozjs_sys-153.8.0-0/mozjs/build/moz.configure/toolchain.configure:1494`:
  `if info.type in ("clang", "clang-cl") and info.version < "19.0": raise FatalCheckError(...)`.

## 3. Build limpio normal (S0, `mozjs_sys` precompilado)

### 3.1 Intento con el entorno literal (sin `PKG_CONFIG`)

Se ejecutó `clean-build/scripts/build-clean.sh` con el entorno literal indicado
(`CARGO_BUILD_JOBS=2 CC=clang CXX=clang++ LIBCLANG_PATH=/usr/lib/llvm-18/lib`, sin shims ni
`CPATH`; `PATH` con mamba delante). A los **10:13** seguía compilando dependencias (419
líneas `Compiling`, aún sin llegar a `yeslogic-fontconfig-sys`) y se interrumpió al
reproducir el bloqueo de forma aislada para no gastar otro build de ~25 min que iba a fallar
en el mismo punto. El log del intento queda en `results/build-exact-env.log` (ignorado por
git).

Sonda aislada con una dependencia directa `yeslogic-fontconfig-sys = "=6.0.2"` en
`/tmp/opencode/pkgprobe`, mismo `env -i` y `PATH` con mamba, `cargo build --offline`:

```text
   Compiling yeslogic-fontconfig-sys v6.0.2
error: failed to run custom build command for `yeslogic-fontconfig-sys v6.0.2`
...
  thread 'main' panicked at .../yeslogic-fontconfig-sys-6.0.2/build.rs:8:62:
  called `Result::unwrap()` on an `Err` value: "\npkg-config exited with status code 1
> PKG_CONFIG_ALLOW_SYSTEM_LIBS=1 PKG_CONFIG_ALLOW_SYSTEM_CFLAGS=1 pkg-config --libs --cflags fontconfig

pkg-config output:
  Package fontconfig was not found in the pkg-config search path.
  Perhaps you should add the directory containing `fontconfig.pc'
  to the PKG_CONFIG_PATH environment variable
  No package 'fontconfig' found
...
"
rc=101
```

La misma sonda con `PKG_CONFIG=/usr/bin/pkg-config` termina con `rc=0` en 0,79 s.

### 3.2 Variante mínima (build limpio real, `target/` vacío)

Se borró `clean-build/target` y se ejecutó desde cero:

```bash
cd /tmp/opencode/wt-servo-clean
CLEAN_PKG_CONFIG=/usr/bin/pkg-config \
CLEAN_JOBS=2 CLEAN_TIMEOUT_SECS=2700 \
CLEAN_LOG_FILE="$PWD/experiments/servo-shell/clean-build/results/build-clean.log" \
./experiments/servo-shell/clean-build/scripts/build-clean.sh
```

El script ejecuta, en `experiments/servo-shell/s0` y bajo `env -i`:

```bash
/usr/bin/time -v timeout --kill-after=20s 2700 \
  cargo build --release --locked
```

con `CC=clang CXX=clang++ LIBCLANG_PATH=/usr/lib/llvm-18/lib CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=/tmp/opencode/wt-servo-clean/experiments/servo-shell/clean-build/target
PKG_CONFIG=/usr/bin/pkg-config` y sin `CPATH`, `CFLAGS`, `CXXFLAGS`, `LDFLAGS`,
`LIBRARY_PATH`, `PKG_CONFIG_PATH`, `RUST_FONTCONFIG_DLOPEN` ni shims de `s0`.

Resultado real (`results/build-clean.log`):

| Métrica | Valor |
|---|---:|
| Código de salida | **0** |
| Tiempo pared (`/usr/bin/time` Elapsed) | **25:13.36** (1513,36 s) |
| `cargo` (`Finished`) | 25m 13s |
| CPU / user / sys | 198 % · 2876,51 s user · 133,15 s sys |
| RSS máximo (`time -v`) | 3 858 624 kB (~3,68 GiB) |
| `target/` final | 3 144 355 836 bytes (**2,93 GiB**) |
| Avisos de compilación | 0 |
| `mozjs_sys` usado | archivo precompilado `libmozjs-x86_64-unknown-linux-gnu.tar.gz` (19 042 151 bytes) |
| Binario | `target/release/servo-s0-shell` |
| Tamaño binario | **159 773 272 bytes (152,37 MiB)** |
| SHA-256 binario | `bd649d5e6eb1a3d9fe9b1bb8537f8d578fadc40400a1d39267d20a8d95077757` |
| `ldd` | `libstdc++.so.6`, `libz.so.1`, `libfontconfig.so.1`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` (+ `libfreetype.so.6`/`libpng16`/etc. transitivas del sistema) |

El binario del build limpio es ~161 KB más pequeño que el histórico de S0 (159 934 864
bytes), coherente con enlazar fontconfig/freetype/zlib del sistema en vez del shim y libz
empaquetada; no se cambió el código de `s0/`.

### 3.3 Smoke funcional del binario limpio

```bash
./experiments/servo-shell/clean-build/scripts/smoke.py \
  --scenario local --out-dir "$PWD/experiments/servo-shell/clean-build/results"
```

`clean-build/scripts/smoke.py` reutiliza `s0/scripts/smoke.py` e `s0/scripts/measure.py`
(no duplica ni modifica `s0/`), cambiando solo las rutas globales al binario y resultados de
`clean-build/`. Resultado (`results/local.result.json`):

- `ok=true`, `exit_code=0`, **0 procesos huérfanos**, 1 proceso / 47 hilos.
- `window_ready=0,756 s`, `load_complete=0,893 s` (primera ejecución tras el build, máquina
  con carga; no es medición canónica de arranque).
- PSS 230,65 MiB, privada 218,27 MiB, RSS sumado 248,19 MiB, CPU 11,45 % de 1 núcleo en la
  ventana de 4 s (Xvfb ruidoso; solo smoke funcional, no sustituye las mediciones S0/S1).
- Entrada real con `xdotool`: `input=hola`, `clicks=1`, scroll hasta `scroll=760`; sin
  `S0_ERROR`/`S0_WARN`/panics.

## 4. Prueba de `MOZJS_FROM_SOURCE=1`

Comando real (mismo `target/` del build limpio para recompilar `mozjs_sys` y sus
dependientes sin repetir otros 25 min de crates ya compilados; `MOZJS_FROM_SOURCE` es
`rerun-if-env-changed` en `mozjs_sys/build.rs`):

```bash
cd /tmp/opencode/wt-servo-clean
CLEAN_MOZJS_FROM_SOURCE=1 CLEAN_JOBS=2 CLEAN_TIMEOUT_SECS=1800 \
CLEAN_PKG_CONFIG=/usr/bin/pkg-config \
CLEAN_LOG_FILE="$PWD/experiments/servo-shell/clean-build/results/build-mozjs-source.log" \
./experiments/servo-shell/clean-build/scripts/build-clean.sh
```

Resultado real (`results/build-mozjs-source.log`):

| Métrica | Valor |
|---|---:|
| Código de salida | **101** |
| Tiempo pared (`/usr/bin/time`) | **0:04.18** (4,18 s) |
| `mozjs_sys` | recompilado desde fuente (detectó `MOZJS_FROM_SOURCE=1`) |
| Timeout | no (fallo inmediato de configure) |
| Binario previo | intacto, mismo SHA-256 `bd649d5e…077757` |

Errores literales relevantes:

```text
Environment variable MOZJS_FROM_SOURCE is set. Building from source directly.
...
checking for the target C compiler... /usr/bin/clang
checking whether the target C compiler can be used... no
...
DEBUG: Executing: `/usr/bin/clang /tmp/conftestzgxie3h9.c -E`
DEBUG: COMPILER = clang
DEBUG: VERSION = 18.1.3
...
ERROR: Only clang/llvm 19.0 or newer is supported (found version 18.1.3).
gmake: *** [.../mozjs_sys-153.8.0-0/makefile.cargo:215: maybe-configure] Error 1
...
thread 'main' panicked at .../mozjs_sys-153.8.0-0/build.rs:289:5:
assertion failed: result.status.success()
```

Qué falta exactamente: un **clang/llvm ≥ 19**. En esta Ubuntu 24.04 hay candidatos apt
`clang-19`, `llvm-19-dev`, `libclang-19-dev` y `libclang1-19`
(`1:19.1.1-1ubuntu1~24.04.2` en `noble-updates/universe` y `noble-security/universe`),
pero no están instalados y `sudo -n true` falla por contraseña. Con permisos, el siguiente
intento sería `sudo apt install clang-19 libclang-19-dev llvm-19-dev` y ejecutar el build
con `CC=clang-19 CXX=clang++-19 LIBCLANG_PATH=/usr/lib/llvm-19/lib` y
`CLEAN_MOZJS_FROM_SOURCE=1`. No se parcheó `mozjs_sys` ni se relajó la comprobación de
versión; tampoco se intentó con un clang simulado.

Nota: en el log de make aparece además `cat: reconfigure.inputs: No such file or directory`
(ruido del `makefile.cargo` al no existir aún el archivo), pero configure sí se ejecutó y
el bloqueo real es la versión de clang.

## 5. Conclusión y recomendación

- **Build limpio normal reproducible:** sí, con clang 18 + `-dev` del sistema, sin shims ni
  `CPATH`; solo hay que evitar el wrapper de `pkg-config` de mamba
  (`PKG_CONFIG=/usr/bin/pkg-config` o poner `/usr/bin` antes en `PATH` para pkg-config). El
  tiempo real de cero es **~25 min** con 2 jobs en este ThinkPad X270 (los ~11–13 min de
  S0/S1 eran con caché/recompilaciones parciales). `target/` ocupa ~2,9 GiB.
- **`MOZJS_FROM_SOURCE=1` no es viable hoy en esta máquina** por `clang 18.1.3 < 19.0`;
  no es un problema de `libclang`/bindgen ni de cabeceras. Instalar `clang-19` +
  `libclang-19-dev` + `llvm-19-dev` y repetir con `CC=clang-19 CXX=clang++-19
  LIBCLANG_PATH=/usr/lib/llvm-19/lib`; reservar un timeout amplio (el build completo desde
  cero ya tarda ~25 min y añade la compilación C++ de SpiderMonkey).
- Los scripts históricos `s0/` y `s1/` no se tocaron ni se re-midieron; sus workarounds
  siguen siendo válidos para reproducir sus números, pero para S2 se puede partir de
  `clean-build/scripts/build-clean.sh` y retirar el shim fontconfig/`CPATH` de libz-sys.
- Evidencia cruda local (logs ignorados por `.gitignore`): `results/build-clean.log`,
  `results/build-exact-env.log`, `results/build-mozjs-source.log`,
  `results/probe-fontconfig-*.log`, `results/local.log`; resultados versionados:
  `results/build.json`, `results/local.result.json`, `results/local.metrics.json`,
  `results/_summary.json`.
