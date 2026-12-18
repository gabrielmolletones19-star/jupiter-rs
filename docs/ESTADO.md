# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase7-escudos-cookies-cosmeticos` (Fase 7 completa; ver
  `git log -1` en `master`). Antes: `daa20ab` (Fase 7a: Escudos por sitio).

## Bloque cerrado: Fase 7b — cosméticos, scriptlets y avisos de cookies
Compila release en Windows/Victus y **45 pruebas unitarias** pasan (`scripts\build.cmd test
--release`). Incluye:
- **Config** (`config.txt`): `cosmetic_filters=1`, `scriptlets=1`, `cookie_notices=1`
  (además de `shields_enabled` y `shields_allowlist`). Toggles en la página de Escudos
  (`cosmetic_filters=0|1`, `scriptlets=0|1`, `cookie_notices=0|1`).
- **Inyección por página** (`client.rs`): `LoadHandler::on_load_start` + refuerzo en
  `on_load_end` ejecutan JS autocontenido (guard por URL para no duplicar):
  - CSS cosmético con los `hide_selectors` de `Engine::url_cosmetic_resources` + selectores
    integrados de avisos de cookies (`COOKIE_NOTICE_SELECTORS`: OneTrust, Cookiebot, Didomi,
    Quantcast, Cookie Law Info, Complianz, etc.).
  - **Scriptlets** con catálogo propio de recursos (`scriptlet_resources`): `set.js`
    (`set`/`set-constant`), `nowoif`, `nowebrtc`, `noeval`, `ra`/`remove-attr`, `rc`/`remove-class`,
    `cookie-remover`, `no-xhr-if`, `no-fetch-if`, `set-local-storage-item`, `aopr`, `aopw`.
    Las reglas `+js(...)` de las listas se resuelven con `Engine::use_resources`.
  - **Avisos de cookies**: scriptlet de limpieza que oculta banners incluso en shadow DOM y
    marca `message`/atributo para diagnóstico; se puede desactivar sin tocar cosméticos.
  - **Genéricos clase/id**: el JS escanea clases/ids del DOM y avisa por consola
    (`__JUPITER_COSMETIC__:clases|ids`); el browser process llama
    `Engine::hidden_class_id_selectors` y aplica el CSS resultante.
- **Página de Escudos**: nueva tarjeta «Filtros de página» con toggles para cosméticos,
  scriptlets y avisos de cookies; se mantiene allowlist, stats y reset.
- **Medición**: reposo 5 procs / 290 MiB WS / 185 privada / 0,03 núcleo (sin regresión).
  Validado en vivo: `#cookie-banner` oculto (`display:none`, `__jupiterCookieCleanup>0`),
  `#AC_ad` genérico oculto por CSS (`jup-shields-generic`), toggle de avisos de cookies
  off/on comprobado recargando la página. Captura `docs/capturas/despues-escudos-filtros.png`.

## Bloques anteriores (ya en `master`)
- **Fase 7a** (`daa20ab`): Escudos por sitio, allowlist persistente, stats globales/sitio por
  tipo, página de Escudos y fix de origen en `ResourceRequestHandler`. 43 tests; 290 MiB.
- **Rediseño visual CEF Views** (`cf7c81a`): barra nativa, DWM oscuro/esquinas Win11, páginas
  internas con `page_theme.rs` y capturas antes/después.
- **Memory Saver v2 / Fase 6** (`ce19fc5`): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes, 37 tests.
- **Spike egui + CEF OSR** descartado (rama `experiments/egui-shell`, no mergeada): 334 MiB vs
  293 en reposo y 0,84 vs 0,23–0,25 núcleo en YouTube 4K.

## Siguiente bloque propuesto
- Fase 8 (lo diferencial): paleta `Ctrl+K`, página de inicio con widgets (reloj, clima,
  Pomodoro, sonidos, accesos, fondos), temas/acento/Mica, juegos offline, updater e instaladores.
  Alternativas rápidas: pestañas de fondo dormidas al arrancar y favicons.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8 o el bloque que priorice
> Gabriel.
