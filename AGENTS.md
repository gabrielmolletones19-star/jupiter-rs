# AGENTS.md — contrato de trabajo para agentes (Jupiter Rust)

Guía breve y **autoritativa** para cualquier agente (opencode, Claude Code, etc.) que trabaje
en este repositorio. Si algo choca con otro documento, mandan este archivo,
[`docs/ESTADO.md`](docs/ESTADO.md) y [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Qué es el proyecto

Navegador de escritorio **Windows + Linux**: shell y UI nativa en Rust (CEF Views,
`src/native_ui.rs`) sobre **CEF/Chromium 158** (`cef = 158.1.1`), con núcleo compartido en
`crates/jupiter-core` y una capa de motor neutral en `src/engine.rs` (`EngineBackend`, hoy
`CefBackend`). Licencia **JRAL-1.0** (atribución visible obligatoria); no copiar código GPL-3.0.

## Fuentes de verdad (leer solo esto al empezar)

| Archivo | Para qué sirve |
|---|---|
| `AGENTS.md` | este contrato: reglas, comandos, definición de terminado |
| [`docs/ESTADO.md`](docs/ESTADO.md) | foto actual: versión, tests, CI, límites y decisiones |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | **único backlog vivo** (Ahora / Siguiente / Después) |
| [`docs/CEF-FALLOS.md`](docs/CEF-FALLOS.md) | fallos CEF/cef-rs resueltos (#1–#23) antes de tocar handlers |
| [`docs/EXPERIMENTOS.md`](docs/EXPERIMENTOS.md) | motores alternativos medidos (WebView2, WebKitGTK, wry, Servo) |
| [`docs/CODECS.md`](docs/CODECS.md) | estado de códecs/DRM y alternativas |
| [`docs/BENCHMARK.md`](docs/BENCHMARK.md) | resumen de mediciones vigentes y cómo medir |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | convenciones técnicas, protocolo de medición y git |

`docs/historial/` es **archivo histórico congelado**: no es fuente de verdad y no hace falta
leerlo (solo si investigas por qué se tomó una decisión pasada). `docs/MAPA.md` describe qué
hay y qué falta; no es un plan de ejecución.

## Comandos

```bash
# Verificación completa (tests + clippy + diff + enlaces + conteo de tests)
bash scripts/verify.sh

# Sueltos
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
git diff --check

# Build/ejecución Linux
bash scripts/build.sh build --release --locked
LD_LIBRARY_PATH=target/release ./target/release/jupiter-rs

# Windows (cmd)
scripts\build.cmd test --release --locked
scripts\build.cmd build --release --locked
```

Si `cargo` no está en el `PATH`, prueba
`export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"`.
La primera compilación descarga CEF 158 (~1 GB) y tarda varios minutos; compilar en release con
la app abierta falla en Windows (el `.exe` está bloqueado).

## Reglas duras

1. **`master` = CEF/Chromium, estable y compilable en Windows y Linux.** Nada experimental entra
   directo a `master`. Los experimentos de motor viven en ramas `experiments/*`.
2. **Puerta para cambiar de motor**: ≥30 % menos RAM/PSS **y** procesos que CEF en la misma
   máquina, CPU/1080p no peor y matriz de webs/formularios/login con paridad funcional. Si no
   pasa, se queda en laboratorio y se documenta en `docs/EXPERIMENTOS.md`.
3. **Una tarea = una rama = un PR**: `feat|fix|docs|experiments/<tema>-<autor>`. Commits chicos
   en español e imperativo. No mezclar refactor grande con feature en el mismo PR.
4. **Medir antes/después** en todo cambio de rendimiento (RAM, procesos y CPU/GPU si aplica).
   Anotar el resultado en el PR y en [`docs/BENCHMARK.md`](docs/BENCHMARK.md) (resumen; detalle
   largo en `docs/historial/` si hiciera falta).
5. **La barra del navegador es nativa en Rust (CEF Views)**. No volver a meter un renderer web
   fijo para pestañas/barra; las páginas internas ricas se renderizan bajo demanda en una pestaña.
6. **No tocar otros proyectos ni ventanas reales del escritorio.** Pruebas de UI solo en Xvfb
   aislado o contra Jupiter con CDP opt-in (`JUPITER_CDP_PORT>0`); nunca controlar ventanas del
   escritorio real ni abrir puertos CDP sin esa variable. Usar perfiles/datos temporales aislados.
7. **Nada de binarios ni secretos en el repo** (tokens, contraseñas, claves). CEF se descarga al
   compilar. No incrustar builds de CEF/códecs de terceros sin auditar procedencia y revisar
   licencias/patentes (ver `docs/CODECS.md`).
8. **Documentación**: al terminar, actualizar **solo** `docs/ESTADO.md` (si cambió la foto),
   `docs/ROADMAP.md` (estado del item) y `CHANGELOG.md` (solo en release). No pegar bitácoras ni
   historiales en README/MAPA/BENCHMARK; si hay que archivar detalle, `docs/historial/`.
   Los enlaces internos deben resolver: `bash scripts/verify.sh` lo comprueba.
9. **Fallos de CEF**: antes de tocar handlers/delegados CEF lee [`docs/CEF-FALLOS.md`](docs/CEF-FALLOS.md).
   Si descubres uno nuevo, añádelo con el número siguiente en el mismo PR que lo resuelve.
10. **Textos de UI**: cualquier literal nuevo va con clave en los tres catálogos
    (`crates/jupiter-core/locales/{es,en,ru}.txt`); el test de paridad de `i18n` lo exige.
11. **No puedes probar un SO**: dilo explícitamente en el PR (no asumas que compila/pasa en el
    otro). `master` debe seguir compilando en ambos.
12. **Seguridad**: reportes privados según `SECURITY.md`; nunca datos reales de usuario en
    pruebas, capturas o logs.

## Definición de terminado (DoD)

- `bash scripts/verify.sh` en verde (o equivalentes Windows + clippy si trabajas en Windows).
- Si toca UI: smoke real en Xvfb (X11) o Xvfb + CDP; captura si aporta.
- Si toca rendimiento: medición antes/después anotada.
- Docs actualizados según la regla 8; sin ramas/worktrees temporales huérfanos.
- PR con: qué/por qué, archivos tocados, cómo se probó (SO), medición si aplica y pendientes.

## Inicio de sesión (60 s)

1. Leer `AGENTS.md`, `docs/ESTADO.md` y `docs/ROADMAP.md` (no hace falta más).
2. `git fetch origin && git status --short --branch && git worktree list && git log --oneline -5`
3. Elegir el primer item no bloqueado de **Ahora** en `docs/ROADMAP.md` (o el issue que indique).
4. Si vas a tocar CEF: `docs/CEF-FALLOS.md` y `CONTRIBUTING.md` §5.
5. Al cerrar: actualizar `docs/ESTADO.md`/`docs/ROADMAP.md` y abrir PR; un solo tema por PR.

## Mapa rápido del repo

- `src/` (binario, depende de `cef` + `jupiter-core`): `main.rs` (arranque, `--apply-update`),
  `app.rs` (`CefApp`, flags de rendimiento/GPU, scripts inyectados), `engine.rs`
  (`EngineBackend` + `CefBackend` + eventos), `browser.rs` (ventana, pestañas, navegación,
  sesión, Memory Saver), `client.rs` (handlers/delegados CEF), `native_ui.rs` (UI nativa CEF
  Views), `state.rs` (`AppState`), `shortcuts.rs`, `win_chrome.rs`, `single_instance.rs` y
  fachadas CEF de cada página (`settings.rs`, `history.rs`, `bookmarks.rs`, `downloads.rs`,
  `newtab.rs`, `palette.rs`, `shields_page.rs`, `games.rs`, `passwords.rs`, `profiles.rs`,
  `privacy.rs`, `update.rs`, `page_theme.rs`).
- `crates/jupiter-core/src/` (puro, sin CEF/UI): `config`, `page_state`, `memory`, `page_theme`,
  `history`, `history_import`, `bookmarks`, `autocomplete`, `html`, `shields`, `shields_page`,
  `games`, `palette`, `downloads`, `newtab`, `settings`, `favicon`, `privacy`, `profiles`,
  `passwords`, `update`, `i18n`, `shortcuts`, `youtube`.
- `crates/jupiter-core/locales/`: `es.txt`, `en.txt`, `ru.txt`.
- `docs/`: ver tabla de fuentes de verdad + `MAPA.md`, `TESTING.md`, `LANZAMIENTO.md`,
  `I18N.md`, `UI-EGUI.md`, `REFERENCIA-YTM-RS.md`, `historial/`.
- `scripts/`: `build.sh`/`build.cmd`, `package-linux.sh`, `package-windows.ps1`,
  `release-windows.ps1`, `bench.sh`/`bench.ps1`, `shot-window.ps1`, `verify.sh`.
- `installer/jupiter-rs.iss` (Inno Setup 6), `assets/`, `.github/workflows/` (CI + release).

## Reparto

Gabriel Molletones (`@gabrielmolletones19-star`) mantiene todo y revisa los PRs. Yeison y Tarek
tienen la puerta abierta; no hay áreas asignadas. Ver `CONTRIBUTING.md`.
