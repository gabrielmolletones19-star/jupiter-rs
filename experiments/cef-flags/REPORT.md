# Experimento de flags CEF — carril 4 (Linux/Xvfb, 2026-12-19)

Rama experimental: `experiments/cef-flags-gabriel-linux` (worktree
`/tmp/opencode/wt-cef-flags`, base `master` `4bdd448`). **Sin merge ni push.**
Objetivo: medir flags de CEF 158 para reducir procesos/RAM/CPU sin romper
compatibilidad, con benchmark reproducible y dejando `src/app.rs` idéntico a `master`.

## 1. Entorno y versiones

- Máquina: ThinkPad X270, 4 hilos lógicos, 7,8 GiB RAM, Linux Mint 22.2 (Zara),
  kernel `7.0.0-44-generic`.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1
  (3acc79c0c 2026-11-05)`, build **release** reproducible (`cargo build --release`,
  ~12 178 272–12 179 120 bytes según candidato).
- CEF: crate `cef 158.1.1+158.0.7` / `libcef` runtime 158.1.1 (Chromium
  `158.0.8127.108` según `/json/version`).
- Automatización: Python 3.12.3, `xdotool 3.20160805.1`, `xvfb 2:21.1.12-1ubuntu1.9`,
  `dbus 1.14.10-4ubuntu4.1`.
- Render software en Xvfb: ANGLE/Mesa **llvmpipe** (LLVM 20.1.2, Mesa 25.2.8).
- CDP solo opt-in con `JUPITER_CDP_PORT` al lanzar (se usó en todas las corridas para
  abrir/verificar pestañas; mismo ajuste en baseline y candidatos).

## 2. Fixture y protocolo

Fixture local [`fixture/server.py`](fixture/server.py) + [`fixture/fixture.js`](fixture/fixture.js):

- 3 orígenes distintos servidos en loopback: **A** `127.0.0.1:<portA>`, **B**
  `localhost:<portB>`, **C** `127.0.0.2:<portC>` (puertos libres dinámicos por
  ejecución; se guardan en cada JSON de resultados).
- 3 pestañas abiertas por la app con UI real (`xdotool`): pestaña inicial + `Ctrl+L`
  a A, `Ctrl+T` + `Ctrl+L` a B, `Ctrl+T` + `Ctrl+L` a C (C queda activa).
- Cada página incluye **2 iframes cross-site** a los otros dos orígenes (6 iframes
  en total), script inline, `/fixture.js` externo, `fetch` same-origin y
  cross-origin a `/api/ping` (CORS), `postMessage` de cada iframe al padre y un
  enlace de descarga. Títulos/DOM/valores calculados con JS por página e iframe.
- Verificación por repetición: **93 checks** (3 targets, títulos, `location`/DOM,
  `calc` JS, `inlineRan`, `fetch`, `crossFetch`, 6 iframes con `origin`,
  `messageOrigin`, título, `calc` y `fetch`) + peticiones registradas en el servidor
  (**33 requests**: 3 documentos, 6 frames, 9 `fixture.js`, 12 pings y 3 favicons
  204; sin errores HTTP). Se comprueba además que `performance.timeOrigin` no cambie
  entre carga, reposo y fin de medición (detecta recargas/descarte de pestañas).
- Aislamiento: Xvfb propio en display libre, `-screen 0 1440x940x24` para que la
  ventana de la app **1280x860** en `(140,70)` quepa entera, `HOME` y `XDG_*`
  temporales bajo `/tmp/opencode/cef-flags-runs/`, sin tocar el escritorio real.
- Para evitar descargas de Escudos durante el benchmark se copia
  `~/.local/share/JupiterRust/lists-v2.txt` (>50 KB, mtime reciente) a la caché
  temporal; si no existe, se genera una caché local >50 KB. Así no hay red externa
  variable entre repeticiones.
- Medición: 3 repeticiones por candidato. Tras cargar y verificar las 3 pestañas se
  esperan **10 s de reposo estable** y se mide una ventana de **10 s**:
  - PSS/RSS/privada (`Private_*`) de `/proc/<pid>/smaps_rollup` sumados sobre todos
    los procesos `jupiter-rs` de la instancia propia (seleccionados por sesión/grupo/
    descendientes/`exe` del binario; nunca se usan `pkill`/`pgrep` por patrón para
    matar; los PIDs propios se registran y se terminan por proceso/grupo propio).
  - CPU en **% de un núcleo** por delta de `utime+stime` de `/proc/<pid>/stat`
    (resolución 0,1 % en 10 s) y nº de hilos.
  - Tipo de proceso: `SystemInfo.getProcessInfo` por CDP para clasificar los hijos
    de CEF (en Linux los renderers forkeados desde zygote conservan
    `--type=zygote` en `/proc/<pid>/cmdline`; no se deben contar como zygotes).
  - Arranque: `window_ready` (lanzamiento → ventana visible con `xdotool`) y
    `fixture_ready` (lanzamiento → 3 pestañas verificadas; incluye la automatización
    `xdotool` con pausas fijas, ~6,8–7,0 s; `cdp_ready` ~0,86–0,91 s).
- Cada repetición usa proceso nuevo y `HOME`/`XDG_*` nuevos; Xvfb y servidor del
  fixture se reutilizan dentro del candidato. Se registra el nº de procesos/hilos,
  PSS, RSS, privada, CPU, desglose por proceso, cmdline efectiva y salida/errores.
  Al terminar cada repetición: 0 PIDs propios huérfanos.

## 3. Flags probados y sintaxis real

| Candidato | Parche | Cambio en `src/app.rs` | Sintaxis/efecto real |
|---|---|---|---|
| `baseline` | — (master) | sin cambios | `--enable-features=AcceleratedVideoDecodeLinuxGL,VaapiIgnoreDriverChecks`; `--disable-features` efectivo: `AudioServiceOutOfProcess,AutofillActorMode,GlicActorUi,KillOnInvalidNavigationHeaders,LensOverlay,SpareRendererForSitePerProcess`; resto de switches de `app.rs` (`ignore-gpu-blocklist`, `disable-background-networking`, `disable-component-update`, `disable-sync`, `no-pings`) |
| `candidate-a` | `patches/01-candidate-a-site-per-process.patch` | `add_disabled_feature(cmd, "SitePerProcess");` | añade `SitePerProcess` a `--disable-features`: `--disable-features=…,SitePerProcess` (feature de Chromium; no `--disable-site-isolation-trials`) |
| `candidate-b` | `patches/02-candidate-b-renderer-process-limit-2.patch` | `append_switch_value_if_missing(cmd, "renderer-process-limit", "2");` + helper | switch Chromium `--renderer-process-limit=2` (valor con `=`; comprobado en `on_before_command_line_processing` con `cmd.switch_value` = `"2"`; CEF no deja verlo en `/proc` del browser y Chromium no lo propaga al cmdline de utility, pero el efecto medido es reproducible) |
| `candidate-c` | `patches/03-candidate-c-combo-a-b.patch` | ambos cambios | `--disable-features=…,SitePerProcess` + `--renderer-process-limit=2` |

Notas observadas de sintaxis/efecto:

- `on_before_command_line_processing` se invoca en CEF también para procesos hijos;
  el valor efectivo de `--disable-features`/`--enable-features` se ve en el cmdline
  del utility de red (`effective_switches` en los JSON). El `/proc/<pid>/cmdline`
  del proceso browser no refleja los switches añadidos por CEF.
- `SitePerProcess` desactivado reduce renderers 6→4 y procesos 12→10, pero no a 3
  renderers (queda un renderer extra de la pestaña inicial/iframe).
- `--renderer-process-limit=2` solo baja de 6→4 renderers (12→10 procesos), igual
  que A; combinado con `SitePerProcess` off sí llega a **2 renderers / 8 procesos**
  para 3 pestañas + 6 iframes (un renderer aloja más de una pestaña; su PSS sube a
  ~75 MiB).
- No se probaron `--single-process` ni flags claramente inseguros. No se probó
  `IsolateOrigins` porque el objetivo era reducir aislamiento/procesos y ya se midió
  la combinación de aislamiento off + límite de renderers.

## 4. Resultados (3 repeticiones, media ± desviación típica [mín–máx])

Cada candidato: 3/3 repeticiones con verificación funcional y `timeOrigin` estable;
regresión 6/6 pasos OK; sin crashes, sin procesos huérfanos.

| Candidato | Procesos | Renderers | Hilos | PSS (MiB) | RSS sumado (MiB) | Privada (MiB) | CPU (% 1 núcleo) | Ventana lista (s) | Fixture listo (s)* | Funcional |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `baseline` | 12 ± 0 [12–12] | 6 ± 0 [6–6] | 155,67 ± 2,08 [154–158] | **584,65 ± 2,43** [582,91–587,42] | 1500,01 ± 4,03 [1497,66–1504,66] | **385,28 ± 2,44** [383,43–388,05] | 0,50 ± 0,10 [0,40–0,60] | 0,88 ± 0,05 [0,82–0,91] | 6,95 ± 0,04 [6,90–6,98] | 3/3 OK + regresión 6/6 |
| `candidate-a` (`SitePerProcess` off) | **10 ± 0** [10–10] | **4 ± 0** [4–4] | **131,67 ± 0,58** [131–132] | **564,95 ± 7,39** [558,91–573,19] | 1277,07 ± 7,92 [1270,31–1285,78] | **366,49 ± 7,42** [360,52–374,79] | 0,60 ± 0,10 [0,50–0,70] | 0,86 ± 0,02 [0,83–0,88] | 6,90 ± 0,05 [6,87–6,96] | 3/3 OK + regresión 6/6 |
| `candidate-b` (`--renderer-process-limit=2`) | **10 ± 0** [10–10] | **4 ± 0** [4–4] | **131,33 ± 1,53** [130–133] | **575,49 ± 3,17** [573,35–579,13] | 1289,68 ± 2,78 [1288,05–1292,89] | **377,08 ± 3,37** [374,67–380,93] | 0,56 ± 0,29 [0,40–0,90] | 0,87 ± 0,02 [0,85–0,88] | 6,84 ± 0,03 [6,81–6,88] | 3/3 OK + regresión 6/6 |
| `candidate-c` (A+B) | **8 ± 0** [8–8] | **2 ± 0** [2–2] | **106,67 ± 2,08** [105–109] | **571,70 ± 4,57** [567,91–576,78] | 1072,75 ± 4,36 [1069,02–1077,55] | 387,82 ± 4,75 [383,84–393,07] | 0,63 ± 0,06 [0,60–0,70] | 0,84 ± 0,01 [0,83–0,84] | 7,02 ± 0,06 [6,98–7,09] | 3/3 OK + regresión 6/6 |

\* `fixture_ready` incluye la automatización con pausas fijas de `xdotool` (3
navegaciones); `cdp_ready` fue 0,91 ± 0,03 s (baseline), 0,88 ± 0,02 s (A),
0,89 ± 0,01 s (B) y 0,86 ± 0,01 s (C). Las diferencias de arranque son ruido.

### Diferencia frente a baseline

| Candidato | Δ Procesos | Δ Renderers | Δ Hilos | Δ PSS | Δ RSS | Δ Privada | Δ CPU |
|---|---:|---:|---:|---:|---:|---:|---:|
| `candidate-a` | −2 (−16,7 %) | −2 (−33,3 %) | −24,0 (−15,4 %) | **−19,70 MiB (−3,4 %)** | −222,94 MiB (−14,9 %) | **−18,79 MiB (−4,9 %)** | +0,10 pp* |
| `candidate-b` | −2 (−16,7 %) | −2 (−33,3 %) | −24,3 (−15,6 %) | −9,15 MiB (−1,6 %) | −210,32 MiB (−14,0 %) | −8,20 MiB (−2,1 %) | +0,07 pp* |
| `candidate-c` | −4 (−33,3 %) | −4 (−66,7 %) | −49,0 (−31,5 %) | −12,95 MiB (−2,2 %) | −427,25 MiB (−28,5 %) | +2,54 MiB (+0,7 %) | +0,13 pp* |

\* Diferencia de CPU ≤0,13 pp de un núcleo con cuantización de 0,1 % por tick y
varianza de Xvfb; no es un empeoramiento medible. El RSS sumado sobreestima memoria
compartida (baja sobre todo por tener menos procesos); la métrica física es PSS.

### Valores crudos por repetición (varianza)

| Candidato | PSS reps (MiB) | Privada reps (MiB) | CPU reps (%) | Hilos reps |
|---|---|---|---|---|
| `baseline` | 582,91 / 583,61 / 587,42 | 383,43 / 384,36 / 388,05 | 0,597 / 0,497 / 0,398 | 154 / 155 / 158 |
| `candidate-a` | 573,19 / 558,91 / 562,74 | 374,79 / 360,52 / 364,16 | 0,597 / 0,696 / 0,497 | 131 / 132 / 132 |
| `candidate-b` | 579,13 / 573,35 / 574,00 | 380,93 / 374,67 / 375,63 | 0,398 / 0,398 / 0,895 | 130 / 133 / 131 |
| `candidate-c` | 567,91 / 570,41 / 576,78 | 383,84 / 386,54 / 393,07 | 0,697 / 0,597 / 0,597 | 105 / 109 / 106 |

Desglose por proceso (repetición 1; el resto es equivalente): 1 browser
(~175–180 MiB PSS), 1 GPU llvmpipe (~193–209 MiB), 2 zygotes (1 hilo, ~12–19 MiB),
1 utility de red (~37–39 MiB), 1 utility de storage (~6–9 MiB) y renderers:
baseline 6×~17–26 MiB (~136 MiB total), A 4×~21–33 MiB (~116 MiB), B 4×~21–33 MiB
(~117 MiB), C 2×{~29,~75} MiB (~104 MiB). El proceso GPU software de Xvfb es ~35 %
del PSS y no depende de estos flags, por lo que la reducción neta de PSS es modesta.

## 5. Regresión y limitaciones

`scripts/regression.py` (una sesión nueva por candidato, mismos flags):

1. Navegación UI `Ctrl+L`, 3 pestañas `Ctrl+T` con orígenes distintos, 6 iframes
   cross-site con JS/DOM/fetch/postMessage y 33 requests: **OK (93 checks)** en
   todos.
2. Recarga con `F5`: `timeOrigin`/título/fixture listos cambian correctamente: **OK**.
3. `Ctrl+F` abrir, escribir “fixture” y `Escape`: app viva y 3 páginas intactas:
   **OK** (limitación: el contador nativo de coincidencias no es legible por CDP;
   se comprueba apertura/cierre sin crash y estado de página).
4. `Ctrl+,` abre la página `Ajustes`; `Ctrl+W` la cierra y vuelven las 3 pestañas:
   **OK**.
5. Descarga simple desde el enlace del fixture a `~/Downloads/cef-flags-regression.txt`
   (38 bytes, contenido correcto): **OK**.
6. Estado final: app viva, 3 pestañas, 0 procesos propios huérfanos, salida por
   SIGTERM esperada (`-15`) al limpiar: **OK**.

No se observaron crashes, cierres inesperados ni errores HTTP en ninguna repetición.
En logs de Xvfb/llvmpipe aparece el aviso común `SharedImageManager::ProduceSkia: ...
non-existent mailbox` en baseline/A/B (también en ejecuciones manuales; no fatal);
`app_log.interesting_count` = 0 en las 12 corridas.

Incidencias de automatización (no de los flags): en la primera pasada de
`candidate-c` el `xdotool type` llegó a la página de nueva pestaña (su `<input
autofocus>` robó el foco) y buscó “tml” en Google. Se corrigió el harness para
esperar `document.readyState == complete` del target nuevo y reintentar `Ctrl+L`
una vez; se repitieron **los cuatro candidatos** con el harness definitivo (los
resultados de arriba son de esa pasada final).

Limitaciones: fixture estático con 3 pestañas y 6 iframes (no cubre SPAs pesadas,
vídeo/4K, formularios/login extensos ni ventanas reales); Xvfb usa GPU software
llvmpipe y no es comparable con un display/GPU real; no se validó en Windows/Victus;
desactivar `SitePerProcess` reduce el aislamiento entre sitios/iframes (riesgo de
seguridad/estabilidad no evaluado aquí); `--renderer-process-limit=2` combinado
mete varias pestañas en un renderer, con riesgo de contención/rendimiento bajo
carga real no medido. No se midió reproducción de vídeo 1080p/4K.

## 6. Decisión sobre promoción a `master`

**Ningún candidato merece promoción a `master` tal cual:**

- **`candidate-a`** es el mejor compromiso individual de memoria: −19,7 MiB PSS
  (−3,4 %), −18,8 MiB privada (−4,9 %), −2 procesos/renderers, −24 hilos y misma
  funcionalidad. Pero la ganancia absoluta es pequeña (~20 MiB con GPU software
  dominante), desactiva el aislamiento de sitio para iframes cross-site y no está
  validado en Windows ni en webs pesadas. Solo lo consideraría base de un futuro
  **modo ligero opt-in** tras revisión de seguridad y matriz de webs/Windows, no
  como default.
- **`candidate-b`** no aporta frente a A: mismas −2 procesos/renderers/hilos pero
  solo −9,2 MiB PSS / −8,2 MiB privada y sin ventaja funcional.
- **`candidate-c`** maximiza la reducción de procesos/hilos/RSS (−33 % procesos,
  −31,5 % hilos, −66,7 % renderers, −28,5 % RSS) pero no mejora PSS frente a A
  (−2,2 %) y empeora ligeramente la privada media (+0,7 %); al meter 3 pestañas y
  6 iframes en 2 renderers (uno de ~75 MiB) reduce aislamiento y margen de
  rendimiento. No promocionable sin pruebas de estrés/estabilidad adicionales.

Se mantienen los flags actuales de `master` en `src/app.rs`.

## 7. Reproducción

Todo el código/datos está en `experiments/cef-flags/`:

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
export CEF_PATH="/home/gabriel/Descargas/mi-navegador/jupiter-rs/target/release/build/cef-dll-sys/c682ab09c0bc8462/out/cef_linux_x86_64"
# (run_matrix.sh también autodetecta CEF_PATH si ya hay target compilado)

# Matriz completa: baseline + candidate-a/b/c; compila, mide 3 reps (10 s reposo
# + 10 s ventana), ejecuta regresión y restaura src/app.rs siempre:
REPS=3 SETTLE=10 MEASURE=10 experiments/cef-flags/scripts/run_matrix.sh

# O un subconjunto:
experiments/cef-flags/scripts/run_matrix.sh baseline candidate-a

# Benchmark/regresión por separado (con el binario ya compilado para ese parche):
python3 experiments/cef-flags/scripts/benchmark.py --candidate baseline \
  --reps 3 --settle 10 --measure 10
python3 experiments/cef-flags/scripts/regression.py --candidate baseline

# Fixture manual:
python3 experiments/cef-flags/fixture/server.py --ports 18765,18766,18767 \
  --log /tmp/opencode/cef-flags-req.jsonl
```

- Resultados: `experiments/cef-flags/results/<candidate>.json` (todas las medidas,
  switches efectivos, peticiones, logs y matrices) y
  `results/regression-<candidate>.json`.
- Parches: `experiments/cef-flags/patches/*.patch` (aplicables con `git apply` sobre
  `src/app.rs` de `master`; el estado final del repo tiene `src/app.rs` intacto).
- Logs temporales de cada corrida: `/tmp/opencode/cef-flags-runs/` (Xvfb, app,
  fixture, `server_requests.jsonl`, `app.log`).
