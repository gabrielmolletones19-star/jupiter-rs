# Changelog / Novedades

Todas las versiones relevantes de Jupiter Rust. Formato basado en
[Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado
[semver](https://semver.org/lang/es/).

## [0.2.3] — 2026-12-24

Quinta release pública (Windows + Linux), publicada con el workflow automático (run
`51594338838`, Windows 12m53s + Linux 6m54s):
https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3

- `JupiterRust-setup-0.2.3.exe`: 144 724 489 B — SHA-256 `2148fa5685b4109f941de14bbe72c73ff030931b6a9dbaa1bc25ca989533f3d1`
- `JupiterRust-0.2.3-portable.zip`: 199 003 762 B — SHA-256 `3939e74f10d399e18addf69a012222981dada4f1396e61d3f47336341d870cbc`
- `JupiterRust-0.2.3-linux-x64.tar.gz`: 388 044 263 B — SHA-256 `4db003998e11991f0f2763c1df0669fe73178943c342e9a29eb3e6090a2e0814`
- `JupiterRust-0.2.3-linux-x64.deb`: 271 313 552 B — SHA-256 `18d5beea7d379f85057adffefc0907736e1fc442f01100eddd91649b89542cf1`
- `SHA256SUMS.txt` y `SHA256SUMS-linux.txt`.

Release centrada en el rediseño visual y la accesibilidad:

- **Pase visual Zen rústico** (fases 1 y 2, PR #131/#132): tema Tierra y acento Óxido por
  defecto, páginas internas planas y cálidas, barra nativa y captions oscuros cálidos.
- **Rework de la barra nativa** (PR #134): sin engranaje/orbe duplicados, pestañas y toolbar
  más ligeras, iconos cálidos y campo de dirección protagonista.
- **Popup nativo de Escudos** (PR #135/#136): overlay compacto con estadísticas, acciones por
  sitio/globales y «Ver página completa»; botones Memory Saver/Descargas auto-ocultables
  (`status_buttons=auto|always|never` en Ajustes → Navegación).
- **Pantalla completa HTML** corregida (PR #133): oculta la UI nativa y pone la ventana en
  pantalla completa.
- **Accesibilidad UIA** (PR #144): foco/Esc en barra de búsqueda y popup, controles ocultos
  fuera del árbol, sugerencias con nombres accesibles, diálogos traducidos y textos i18n.
- **CI**: fixes de clippy (`set_find_bar_visible`, PR #146) y del test dependiente de locale en
  Windows (`sleeping_title_uses_host_of_url`, PR #147). **185 tests OK**.
- **Experimentos** documentados en `docs/EXPERIMENTOS.md` (WebView2 multipestaña/suspensión,
  WebKitGTK Linux, wry/Tauri, Servo, egui) sin tocar `master`.
- **Capturas actualizadas** al nuevo diseño en español e inglés (Linux/Windows) y README
  actualizado.

## [0.2.2] — 2026-12-22

Cuarta release pública (Windows + Linux), publicada con el workflow de release automático
(run `51214987758`, Windows 12m25s + Linux 10m23s):
https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.2

- `JupiterRust-setup-0.2.2.exe`: 144 716 879 B — SHA-256 `466e0ce52acebbf9ee376561a83d9bf71d278ced14c825b61b58e1c76411e7c7`
- `JupiterRust-0.2.2-portable.zip`: 198 980 378 B — SHA-256 `6b42ce67af8062d044c0145c4929af8e33a245c8ce3562150b4e2db7469fec0a`
- `JupiterRust-0.2.2-linux-x64.tar.gz`: 388 026 520 B — SHA-256 `aeccb3866cd14c7be1968d6a6ca7564f8e7274f41b5a6a9c44567ec02bd13dc2`
- `JupiterRust-0.2.2-linux-x64.deb`: 271 295 128 B — SHA-256 `33462cbf14b75626aebc6bed3edffbfbaf29bf04d379631ada03f99da51eda60`
- `SHA256SUMS.txt` y `SHA256SUMS-linux.txt`: hashes verificados contra los digests de GitHub.

- **Linux `.deb`** (`JupiterRust-0.2.2-linux-x64.deb`): instala runtime CEF en
  `/usr/lib/jupiter-rs`, lanzador `/usr/bin/jupiter-rs`, `.desktop`, icono 256 px y
  documentación; `Depends` GTK/NSS/X11/ALSA; hash en `SHA256SUMS-linux.txt`.
- **i18n de presets de tema**: nombres y descripciones de los 10 temas traducidos en es/en/ru
  (`theme.<id>.name` / `.description`, con respaldo en el JSON embebido).
- **`<html lang>` correcto**: las páginas internas emiten el idioma activo de `Config` en vez
  de `es` fijo.
- **Lanzamiento**: README tipo landing (aviso beta/experimental/no 100 % Rust, descargas
  Windows + Linux, guía `docs/TESTING.md`, «Cómo se hizo» con divulgación de asistencia de IA
  y revisión/pruebas humanas), posts finales en `docs/LANZAMIENTO.md` y capturas reales en
  inglés (`despues-inicio-widgets-linux-en.png`, `despues-temas-miniaturas-linux-en.png`).
- **181 tests OK** (167 core + 14 bin), clippy `-D warnings` y build release sin avisos.

## [0.2.1] — 2026-12-22

Tercera release pública (publicada con el workflow de release automática, run `51205208235`):
https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.1

- `JupiterRust-setup-0.2.1.exe`: 144 714 833 B — SHA-256 `d12b385e2265504c7dbf682e796be3e980098fd53ad3bec42b2db324cdd2d80c`
- `JupiterRust-0.2.1-portable.zip`: 198 973 531 B — SHA-256 `201f20e143b2022f85b66751a793e1176afc9960ca5ad001ded40272914c592b`
- `JupiterRust-0.2.1-linux-x64.tar.gz`: 387 959 860 B — SHA-256 `94c7ffe313791ce0fbfff6b6c5e1c8dfcca88511d7b7fd8cb6e18ee462dd1666`
  (portable Linux x64 con runtime CEF y `jupiter-rs.sh`, añadido en PR #123; validado desde
  el paquete extraído en Xvfb con datos en `./data` e instancia única)
- `SHA256SUMS.txt` (Windows) y `SHA256SUMS-linux.txt`: hashes verificados contra los digests
  de GitHub.

Release de mantenimiento y producto sobre v0.2.0 (Windows):

- **Idiomas es / en / ruso completos** con auto-detección de variantes (PR #98–#115):
  barra nativa, menú ☰, Ajustes, Nueva pestaña, Paleta, Privacidad, Escudos, Historial,
  Marcadores, Descargas, Perfiles, Contraseñas, Actualizaciones y Juegos (2048, Serpiente,
  Doom).
- **Interfaz**: Ajustes rediseñados con barra lateral y buscador; menú ☰; barra con más aire
  y separación; **miniaturas ricas de temas** dibujadas con CSS en Ajustes (PR #101, #102,
  #117).
- **Accesibilidad**: nombres accesibles UIA en todos los controles de la barra nativa
  (PR #95).
- **Descargas**: pausar, reanudar y cancelar desde la página Descargas (PR #96).
- **Compatibilidad**: el navegador se identifica como Google Chrome en Client Hints/JS para
  webs como WhatsApp/Meta (PR #99); fallback «Abrir en el navegador del sistema» en el menú ☰
  y seguimiento de códecs/DRM en `docs/CODECS.md` (PR #112).
- **Calidad**: CI Linux ejecuta `cargo clippy --release --locked --all-targets -- -D
  warnings` (0 avisos) y acciones actualizadas a v7 (PR #118); corregido test dependiente del
  locale que rompía CI Windows (PR #116).
- **Linux**: corregido el arranque con `ring` (la bóveda de contraseñas metía `libc` antes que
  `libcef.so` en `DT_NEEDED` y CEF abortaba con «close symbol missing»); `build.rs` fija ahora
  `libcef.so` como primer `DT_NEEDED` y el CI lo verifica (PR #119). Instancia única por
  socket Unix validada en GUI real bajo Xvfb (PR #119).
- **Comunidad**: aviso de SmartScreen, GitHub Discussions, plantillas de issues, código de
  conducta y seguridad documentada (PR #110–#111).

### Corregido en el workflow de release

- El primer run de `v0.2.1` falló en el empaquetado porque `Swatinem/rust-cache` limpiaba
  `target\release\libcef.dll` al guardar la caché y el run siguiente restauraba fingerprints
  frescos sin el runtime CEF; se desactivó `cache-targets` en release (PR #121) y el run
  `51205208235` publicó los assets en 9m43s. Dry-run previo `51203652876` OK en 5m49s.

### Limitaciones conocidas

- H.264/AAC y DRM/Widevine no están en el CEF oficial; PDF con visor externo; arrastrar
  pestañas con ratón pendiente; binarios sin firma de código (SmartScreen puede avisar;
  verifica `SHA256SUMS.txt`).

## [0.2.0] — 2026-12-22

Segunda release pública (publicada con el workflow de release automática, run `51131407741`):
https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0

- `JupiterRust-setup-0.2.0.exe`: 144 636 186 B — SHA-256 `af7a18fb597e854c65d8a44a8c85ed16d167da8fa1de482f116eb47033bf0b95`
- `JupiterRust-0.2.0-portable.zip`: 198 751 295 B — SHA-256 `bc244b820e5f95b1efa3c4621b08e132b6552f5f6f09fc306ff4d3120d231c37`
- `SHA256SUMS.txt`: hashes verificados contra los digests de GitHub.

`master` estable CEF con las funciones añadidas desde v0.1.0:

### Añadido

- **Importar historial** de Chrome/Chromium/Edge/Brave/Firefox (SQLite, solo lectura o copia
  temporal) desde la página Historial (PR #78).
- **Doom offline** en la página Juegos: raycaster propio en canvas (PR #79).
- **Privacidad**: página para borrar historial, cookies CEF, caché (en caliente +
  `clear-cache.flag` al arrancar) y lista de descargas, con «Borrar todo» (PR #80).
- **Descargas**: Abrir / Abrir PDF con el visor del sistema, Abrir carpeta y Vaciar lista
  (PR #80).
- **Reordenar pestañas** con `Ctrl+Mayús+Pág.Arriba/Abajo` o desde la paleta (PR #81).
- **Modo incógnito real** con `RequestContext` CEF en memoria (`Ctrl+Mayús+N` o paleta), sin
  historial/sesión/contraseñas, con aviso visible en la nueva pestaña (PR #82 y #84).
- **Instancia única en Linux/macOS** mediante socket Unix (PR #83; validado en compilación y
  tests vía CI en Linux).
- **Exportar/Importar ajustes** con diálogos nativos y validación de `config.txt` (PR #85).
- **Solo HTTPS (HTTPS-only)** opt-in en Escudos: reescribe `http://` público a `https://`
  respetando localhost/redes locales (PR #86).
- **Accesibilidad básica**: foco visible global, `prefers-reduced-motion` y `aria-label` en
  buscadores (PR #87).
- **CI GitHub Actions** para Windows MSVC y Linux x64 con tests y build release (PR #88).
- **Jupiter Rust Attribution License 1.0**: uso comercial y derivados permitidos con
  **atribución visible obligatoria** a Jupiter Rust / Gabriel Molletones; avisos de terceros,
  política de seguridad, plantillas de issues/PR y documentación de comunidad (PR #89 y #92).
- **Release automática** para tags `v*`: tests, build, Inno Setup, portable + instalador,
  `SHA256SUMS.txt`, artifact y GitHub Release (PR #90).

### Cambiado

- `Cargo.toml` y `crates/jupiter-core` pasan a versión `0.2.0`; instalador por defecto `0.2.0`.
- README con capturas, secciones de comunidad/licencia/CI/release y badges.

### Limitaciones conocidas

- H.264/AAC y DRM/Widevine no están en el CEF oficial; extensiones de Chrome no son posibles
  en CEF 158; PDF con visor externo; arrastrar pestañas con ratón pendiente; binarios sin firma
  de código (SmartScreen puede avisar; verifica `SHA256SUMS.txt`).

## [0.1.0] — 2026-12-22

Primera release pública (portable e instalador Inno Setup): navegador Rust + CEF con interfaz
nativa, Escudos, Memory Saver, descargas nativas, historial, marcadores, paleta `Ctrl+K`,
juegos 2048/Serpiente, perfiles, bóveda de contraseñas y aplicador de actualizaciones.
