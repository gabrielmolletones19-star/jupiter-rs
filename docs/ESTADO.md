# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable vive en `master`; lo que está a medias vive en una rama.

## Último punto estable
- `master` = merge del PR de `feat/fase7-escudos-por-sitio` (Fase 7 entrega 1 cerrada; ver
  `git log -1` en `master`). Antes: `cf7c81a` (rediseño visual CEF Views).

## Bloque cerrado: Escudos por sitio — Fase 7a (`feat/fase7-escudos-por-sitio`)
Compila release en Windows/Victus y **43 pruebas unitarias** pasan (`scripts\build.cmd test
--release`). Incluye:
- **Allowlist persistente**: `shields_allowlist=dominio1,dominio2` en `config.txt`
  (`config::normalize_domain` normaliza minúsculas/esquema/ruta/puerto/`www.`). Aplica al dominio
  y subdominios; `Shields::set_allowlist` se carga al arrancar y se actualiza al instante.
- **Stats reales**: `BlockStats` con 8 tipos (Scripts, Imágenes, XHR/fetch, Subframes, Estilos,
  Media, Fuentes, Otros); contador global y mapa por sitio (`Shields::total_stats`,
  `site_stats`, `reset_stats`). El contador de la barra muestra el del sitio activo (o global si
  no hay sitio) y se refresca cada 5 s desde el ticker.
- **Página interna de Escudos** (`src/shields_page.rs`, `https://jupiter.invalid/shields?...`
  interceptado en `RequestHandler::on_before_browse`): tarjeta del sitio actual con estado
  (Protegido / En allowlist / Desactivados / Sin sitio), stats y barras por tipo; tarjeta global
  con toggle; allowlist con quitar/añadir dominio; reinicio de contadores. Enlaces desde el
  botón `Escudos · N` (sustituye al toggle directo) y desde ajustes para el interruptor global.
- **Fix de origen en `ResourceRequestHandler`**: el `frame.url()` podía venir desfasado en la
  carga inicial (data: de la pestaña anterior o vacío), haciendo que el motor no bloqueara;
  ahora se resuelve con `first_party_for_cookies` → `referrer_url` → `frame.url()`.
- **Medición**: reposo 5 procs / 290 MiB WS / 189 privada / 0,01 núcleo (sin regresión).
  Validado en vivo: bloqueo de script+imagen (ad.doubleclick.net y pagead2.googlesyndication.com)
  con contador 2 por sitio y global, allowlist guardada en `config.txt` y bloqueo desactivado al
  recargar. Captura en `docs/capturas/despues-escudos.png`.

### Pendiente de Fase 7 (entrega 2)
- Avisos/política de cookies, filtros cosméticos y scriptlets; ampliar ajustes si hace falta.

## Bloques anteriores (ya en `master`)
- **Rediseño visual CEF Views** (`cf7c81a`): barra nativa con paleta OpenCode/ytm-rs y hover,
  DWM oscuro + esquinas Win11 (`win_chrome.rs`), páginas internas con `page_theme.rs` (nueva
  pestaña, historial, marcadores, ajustes) y capturas antes/después en `docs/capturas/`.
  Medido: 5 procs / 304 MiB WS / 200 privada / 0,01 núcleo.
- **Memory Saver v2 / Fase 6** (`ce19fc5`): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes, 37 tests.
- **Spike egui + CEF OSR** descartado (rama `experiments/egui-shell`, no mergeada): 334 MiB vs
  293 en reposo y 0,84 vs 0,23–0,25 núcleo en YouTube 4K por la copia OSR + textura egui.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en `C:\Users\SMARTAUT17\Documents\navegador\jupiter-rs` (rama `master`). Cuenta GitHub
> personal: `gabrielmolletones19-star` (no preguntar; no tocar `mi-navegador/`; no registrar en
> SAM Horas). Lee `docs/ESTADO.md`, `docs/UI-EGUI.md`, `CONTRIBUTING.md`, `docs/MAPA.md`,
> `docs/BENCHMARK.md`, `git status` y `git log -3`. Sigue con la Fase 7 entrega 2 (cookies,
> cosméticos/scriptlets) o lo que priorice Gabriel.
