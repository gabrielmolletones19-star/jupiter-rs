# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/arranque-dormidas-favicons` (arranque dormido + favicons;
  ver `git log -1` en `master`). Antes: `6282e75` (Fase 7 completa: Escudos).

## Bloque cerrado: arranque con pestañas dormidas + favicons
Compila release en Windows/Victus y **50 pruebas unitarias** pasan (`scripts\build.cmd test
--release`). Incluye:
- **Sesión con pestañas de fondo dormidas al arrancar** (`browser.rs`, `state.rs`): todas las
  pestañas de `session.txt` nacen dormidas sin `BrowserView` (`open_sleeping_tab`, título
  provisional = dominio sin `www.`) y `restore_session` despierta solo la activa. Las de fondo
  muestran `◌` y cargan al hacer clic; se conservan `keep_awake` y el orden. Tooltip
  «En pausa · clic para cargar».
- **Favicons de pestañas** (`favicon.rs` nuevo, `client.rs`, `native_ui.rs`, `state.rs`,
  `Cargo.toml` con `image 0.25` features ico/png/jpeg/gif/webp):
  `DisplayHandler::on_favicon_urlchange` pasa las URLs a `request_tab_favicon`; un hilo con `ureq`
  (timeout 6 s, límite 512 KB, caché por URL) prueba URLs http/https, `data:image/...;base64` y
  respaldo `/favicon.ico` del origen; decodifica a 16×16 y 32×32 RGBA premultiplicado y pinta el
  `LabelButton` con `Image::add_bitmap` a 1.0/2.0. Guardas por petición para no aplicar iconos
  viejos tras navegar.
- **Medición** (4 pestañas, 15 s): antes 8 procs / 477 MiB WS / 249 privada / 4 renderers →
  **5 procs / 278 MiB WS / 149 privada / 1 renderer** (−42 % WS). Validado en vivo: arranque con
  1 target CDP, despertar por clic 1→2→3→4 renderers y favicons PNG (`<link rel=icon>`) e ICO
  (`/favicon.ico`). Capturas `docs/capturas/despues-arranque-dormido.png` y
  `docs/capturas/despues-favicons.png`.

## Bloques anteriores (ya en `master`)
- **Fase 7b** (`6282e75`, PR #5): cosméticos, scriptlets y avisos de cookies; 45 tests.
- **Fase 7a** (`daa20ab`): Escudos por sitio, allowlist persistente, stats globales/sitio por
  tipo, página de Escudos y fix de origen en `ResourceRequestHandler`. 43 tests; 290 MiB.
- **Rediseño visual CEF Views** (`cf7c81a`): barra nativa, DWM oscuro/esquinas Win11, páginas
  internas con `page_theme.rs` y capturas antes/después.
- **Memory Saver v2 / Fase 6** (`ce19fc5`): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes, 37 tests.
- **Spike egui + CEF OSR** descartado (rama `experiments/egui-shell`, no mergeada): 334 MiB vs
  293 en reposo y 0,84 vs 0,23–0,25 núcleo en YouTube 4K.

## Siguiente bloque propuesto
- **Fase 8a**: paleta `Ctrl+K` y página de inicio con widgets (reloj, clima, Pomodoro, sonidos,
  accesos, fondos); después temas/acento/Mica.
- Más adelante: Fase 8b (juegos offline, updater e instaladores) y Memory Saver v3 (política por
  sitio, archivo único de paginación, indicador de RAM liberada, serializar formularios).

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 8 o el bloque que priorice
> Gabriel.
