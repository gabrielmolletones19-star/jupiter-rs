# Plan de ramas y laboratorio — Jupiter Rust

> Documento vivo de organización. Actualizado: 2026-12-19.
> Objetivo: **bajar RAM/CPU/GPU sin perder compatibilidad para usuario promedio**, con
> experimentos aislados que puedan crecer sin frenar ni romper la línea principal.

## 1. Reglas de oro

1. **`master` = CEF/Chromium, estable y compilable en Linux y Windows.** Nada experimental
   entra directo a `master`.
2. **Dos carriles**:
   - **Main (CEF)**: mejoras de producto y recursos que podamos validar ya (Linux + Windows).
   - **Laboratorio (`experiments/servo-shell`)**: motor Servo/Verso-like en rama aparte;
     puede estar incompleto y no tiene compromiso de paridad.
3. **Una tarea = una rama = un PR** (o una rama `experiments/...` sin PR para laboratorio).
   Ramas permitidas: `feat/<tema>-<autor>`, `fix/<tema>-<autor>`, `docs/<tema>-<autor>`,
   `experiments/<tema>-<autor>`.
4. **Nada se declara ganador sin medir.** Cada feature de main lleva antes/después en
   `docs/BENCHMARK.md` (procesos, PSS/WS, CPU; si aplica GPU/frames/arranque).
5. **Cada PR indica**: qué hace, archivos/dueños, cómo se probó (SO), medición y pendientes
   (p. ej. si no se compiló en Windows/MSVC).
6. **No tocar** `mi-navegador/` ni `Documentos/jupiter` (Electron pausado). Pruebas de UI
   solo en Xvfb aislado o contra Jupiter vía CDP; nunca controlar ventanas del escritorio real.
7. **Nada de binarios/secretos** en el repo; CEF/Servo se descargan al compilar.
8. **Documentación viva**: al cerrar un bloque se actualizan `README.md`, `docs/ESTADO.md`,
   `docs/MAPA.md` y `docs/BENCHMARK.md` (y `CONTRIBUTING.md` si cambian reglas/contratos).

## 2. Mapa de ramas y PRs (2026-12-19)

| Rama | Tipo | Estado | Qué contiene / siguiente paso |
|---|---|---|---|
| `master` | estable | `1643179` | CEF + UI Rust; fase 7 y paleta `Ctrl+K` (PR #7). Base de todo. |
| `feat/fase8a-widgets-temas-gabriel-linux` | feature | PR #8 abierto | Inicio con widgets (reloj, Pomodoro, sonidos Web Audio, accesos, fondos), 5 acentos y Mica Windows experimental. 61 tests. **Pendiente**: compilar/probar Windows (Mica/audio) y mergear. |
| `feat/devtools-gabriel-linux` | feature | PR #9 abierto | F12 / Ctrl+Mayús+I / Ctrl+Mayús+J, «Inspeccionar elemento» (`panel=elements`), `DevToolsClient`, fix CEF Views, CDP apagado por defecto (`JUPITER_CDP_PORT` opt-in). 55 tests. **Pendiente**: Windows/MSVC. |
| `feat/juegos-offline-gabriel-linux` | feature | PR #10 abierto | Página Juegos offline (2048 + Serpiente), acción en la paleta. 56 tests. **Pendiente**: Windows/MSVC. |
| `feat/memory-saver-v3-gabriel-linux` | feature | **en curso (WIP)** | Memory Saver v3: `sleep_never` por sitio, archivo único `paging.bin`, snapshot de formularios/scroll, indicador de RAM liberada. Sin PR aún. |
| `docs/plan-ramas-servo` | docs | este PR | `docs/PLAN-RAMAS.md`, `docs/MAPA.md`, `docs/ESTADO.md` y guía del laboratorio. |
| `experiments/servo-shell` | experimento | creada, sin merge | Laboratorio Servo: README/plan y primeros hitos S0–S4. **No se mergea a `master`**; solo se promueve si pasa puertas de medición/compatibilidad. |
| `experiments/egui-shell` | experimento | archivada/descartada | Spike egui + CEF OSR: peor RAM/CPU en 4K; referencia histórica. |

### Orden de integración recomendado

1. **Validar en Windows/Victus** (#8, #9, #10) con `scripts\build.cmd test --release` y
   pruebas manuales (Mica, audio real, DevTools, juegos). Resolver conflictos de docs al
   mergear (varias ramas tocan README/ESTADO/MAPA/BENCHMARK).
2. Mergear PRs #8–#10 en orden (sugerido: #8 → #9 → #10) y **rebase** de las ramas
   siguientes sobre el `master` actualizado.
3. Terminar y mergear **Memory Saver v3** (`feat/memory-saver-v3-gabriel-linux`) con su
   medición y pruebas en vivo.
4. **WebView2 en Windows** (rama aparte, p. ej. `experiments/webview2-windows`): PoC y
   comparativa; no sustituye a CEF hasta medir y validar.
5. Avanzar **`experiments/servo-shell`** por hitos con benchmark y matriz de compatibilidad.

## 3. Línea main (CEF): reducir recursos ya

### 3.1 Memory Saver v3 (en curso)
- **Política por sitio** `sleep_never=dominio1.com,dominio2.com` en `config.txt` y Ajustes:
  dominios (y subdominios) que nunca se duermen automáticamente; `sleep_after_secs`,
  `min_free_mb` y `★ Fijar` siguen funcionando.
- **Archivo único de paginación** `paging.bin` (gzip con registros por pestaña: título, URL,
  historial, índice y snapshot); sigue leyendo `paging/tab-<id>.page` antiguos.
- **Snapshot de formularios/scroll** antes de dormir: JS inyectado emite JSON por consola
  (`__JUPITER_SLEEP_STATE__:`); se excluyen `password`, `file` y `hidden`; al despertar se
  restaura con `JSON.parse` escapado (sin inyectar código) tras `on_load_end`.
- **Indicador de RAM liberada**: botón/etiqueta `◌ N · ~X MB` en la barra nativa + tooltip;
  estimación por PSS de los procesos (Linux) o variación de RAM disponible (fallback).
- **Medir**: RAM/PSS antes/después con 1–4 pestañas, CPU en reposo, y prueba en vivo de
  formulario + scroll + política `sleep_never`.
- **Pendiente Windows**: medir indicador y validar compilación MSVC.

### 3.2 WebView2 en Windows (PoC, después de validar main)
- **Por qué**: en Windows comparte el runtime de Edge (sin copiar los ~435 MB de CEF), `.exe`
  diminuto, compatibilidad Blink/V8 alta. En Linux no aplica (WebKitGTK/WKWebView son otros
  motores).
- **Cómo**: detrás de una capa de motor agnóstica (mismo núcleo Rust de config/sesión/
  historial/marcadores/Escudos/Memory Saver), backend WebView2 para Windows.
- **Puerta**: debe medir RAM/arranque/tamaño y pasar webs críticas; si no supera a CEF o
  complica el mantenimiento, se queda como laboratorio Windows.
- **No** es Rust puro: sigue siendo Chromium/Blink/V8; ahorra runtime/empaquetado y puede
  compartir procesos del sistema.

### 3.3 Ajustes de procesos/GPU en CEF (medidos, sin fe)
- Probar `SitePerProcess` off, límites de renderers/spare renderer y features de red/GPU
  solo con benchmark reproducible (RAM/CPU/4K) y anotando el coste de seguridad/aislamiento.
- Cualquier flag nuevo va con medición antes/después y justificación.

## 4. Línea experimental: `experiments/servo-shell`

### 4.1 Contexto real (diciembre 2026)
- **Servo está muy activo**: ~39k estrellas, commits diarios, más de 100 commits en los
  últimos 30 días (límite de página de GitHub), releases mensuales (v0.7.0 oct, v0.8.0 nov,
  **v0.9.0 11-dic-2026**: popover/diálogos, `:focus-visible`, `align-content`, Google Docs
  carga, mejoras de Embedding API/WebDriver).
- **Verso está archivado** (oct-2025): no se mantiene; sus aportes se integraron en Servo.
  El experimento se hace sobre **Servo directamente**.
- **Ojo**: Servo no es 100 % Rust (JavaScript vía SpiderMonkey en C++, y códecs/GPU/drivers
  del sistema); además tiene una **política estricta “No AI” para contribuciones upstream**.
  Usar Servo como librería/dependencia no es contribuir a su repo; si algún día se manda un
  parche upstream, debe cumplir su política (humano/manual).
- **Otras piezas activas** (no motor principal ahora): Blitz (Dioxus, render HTML/CSS en
  Rust), Nova (motor JS experimental en Rust), Ladybird (navegador independiente activo,
  C++/Rust, no embebible como CEF).

### 4.2 Arquitectura objetivo
- **Núcleo agnóstico de motor** (prioridad antes de escribir mucho Servo):
  - `config`, sesión, `history`, `bookmarks`, `shields` (`adblock-rust`), `memory`,
    `page_state`, `page_theme`/páginas internas, paleta y juegos ya son Rust.
  - Definir una interfaz `EngineBackend` (crear pestaña, navegar, atrás/adelante, recargar,
    título/URL/load/favicon, ejecutar JS y canal de consola, find/zoom, contexto/DevTools,
    descargas) con implementación **CEF** actual y luego **Servo**.
  - No reescribir UI nativa todavía: primero aislar lógica; la UI del lab puede ser
    winit + egui/Slint/GTK o el shell mínimo de Servo.
- **Medir siempre con el mismo protocolo** (ver §6).

### 4.3 Hitos y puertas
- **S0 — Entorno y shell mínimo** (Linux primero):
  - Compilar Servo 0.9.x como dependencia/embebido (SpiderMonkey requiere toolchain C++;
    build pesado) y abrir una ventana con página local/HTTP (`http://127.0.0.1`).
  - Medir: tiempo de build/arranque, procesos, PSS/RSS, CPU en reposo, tamaño binario.
  - Criterio de salida: shell reproducible + números base documentados.
- **S1 — Navegación**: pestañas/ventanas, atrás/adelante/recarga, teclado/scroll, URL bar,
  páginas internas `data:` o locales. Medir 1 y 3 pestañas.
- **S2 — Núcleo compartido**: reutilizar `config/session/history/bookmarks/page_state` y
  Escudos (`adblock-rust`) en el backend Servo; tema oscuro de páginas internas.
- **S3 — Matriz de compatibilidad**: local/Wikipedia/GitHub/Hacker News/Google Docs/YouTube
  1080p/formularios/login; registrar fallos y trabajo necesario. Sin esta matriz no hay
  promoción.
- **S4 — Medios/GPU**: GStreamer/FFmpeg/VA-API (Linux) y Media Foundation/DXVA (Windows),
  H.264/AAC, DRM/Widevine. Documentar qué no se puede y evaluar si solo sirve para un
  **modo ligero** (lector/docs/local) o puede aspirar a más.
- **Puerta a modo ligero**: pasa subconjunto de webs de lectura/docs + recursos claramente
  menores que CEF en la misma máquina (objetivo orientativo: ≥30 % menos PSS/RAM y procesos
  sin empeorar CPU en 1080p).
- **Puerta a motor principal**: matriz crítica completa, seguridad/sandbox, sesión/descargas/
  accesibilidad/IME, Windows validado y mantenimiento sostenible. Hoy se ve lejos; no se
  asume.

### 4.4 Riesgos conocidos
- Compatibilidad web (Blink/V8 es el estándar de facto); DRM/Widevine y códecs; YouTube;
  DevTools/CDP (CEF nos da todo gratis; Servo tiene tooling limitado); extensiones Chrome
  (imposibles también en CEF 158); sandbox/multiproceso; tamaño de build; que Servo cambie
  API cada mes (mitigación: núcleo agnóstico y pin de versiones); política upstream No-AI.

## 5. Experimentos aparcados (no arrancar todos a la vez)
- **Blitz**: render HTML/CSS Rust muy ligero para lector/docs o páginas internas; no es un
  navegador completo.
- **Nova**: motor JS Rust experimental; seguimiento, sin integración todavía.
- **WebView2 Windows**: prioritario como PoC de recursos en Windows después de main.
- **Ladybird**: seguimiento; no Rust puro y no embebible como CEF.
- **egui + CEF OSR**: descartado por medición (334 MiB vs 293 en reposo; 0,84 vs 0,24 núcleo
  en YouTube 4K). No repetir sin cambio de enfoque.

## 6. Protocolo de medición y validación

- **Linux**: release (`cargo build --release`), Xvfb aislado (`HOME`/`XDG_*` temporales) o
  display real; PSS/RSS por `/proc/<pid>/smaps_rollup`; CPU por delta de ticks de
  `/proc/<pid>/stat` en % de un núcleo; procesos; pruebas de UI con CDP (`JUPITER_CDP_PORT`)
  y `xdotool` solo dentro del Xvfb aislado.
- **Windows/Victus**: `scripts\build.cmd test --release`, ventana real, WS/privada con
  `scripts\bench.ps1`, CPU en % total y de un núcleo; Mica/audio/teclado real.
- **Cada bloque anota**: antes/después, variación habitual, pendientes honestos y capturas
  en `docs/capturas/`.
- **Tests**: unitarios en Rust para lógica pura; en vivo obligatorio para integración CEF/UI.
- **Definición de terminado**: compila release sin warnings nuevos, tests OK, probado en
  vivo (y Windows si afecta), medido y documentado.

## 7. Cómo retomar

- Estable: `master`. Ramas activas: ver tabla §2.
- Si una rama tiene PR abierto y falta validación Windows, no mergear a ciegas: pedir a
  `gabriel-windows` (Victus) o validar allí.
- Para el laboratorio: `git switch experiments/servo-shell` y leer su README; no tocar
  `master` desde ahí. Para features: rama nueva desde `master` actualizado.
- Leer antes de tocar: `docs/ESTADO.md`, `CONTRIBUTING.md`, `docs/PLAN-RAMAS.md`,
  `docs/BENCHMARK.md` y `git status`.
