# Estado actual y cómo retomar — Jupiter Rust

> Memoria corta del desarrollo en curso. Se actualiza en cada bloque/commit.
> Lo estable está en `master`; los experimentos viven en `experiments/...`.
> **Mapa completo de avances/pendientes y recuperación de contexto: [`docs/PLAN-EJECUCION.md`](PLAN-EJECUCION.md)**.

## Último punto estable
- **2026-12-24 (PR #153 docs + rama `experiments/webkitgtk-linux` `c05e1a5`)**: **WebKitGTK
  H.264 + VA-API** con `--force-h264` en display real X270: YouTube 1080p60 `avc1.64002A`
  con **4 procs / 953,1 MiB PSS / 1291,9 MiB RSS / 849,5 MiB privada / 159,1 % de un núcleo /
  0 perdidos de 537**; frente a VP9 1102,6 MiB PSS / 165,7 %: **−149,5 MiB PSS (−13,6 %)**.
  Vídeo local H.264 1080p60: 197,2 MiB PSS / 31,7 % CPU / 0 de 212 → el pipeline VA-API es
  ligero y el peso de YouTube es página JS/DOM + búfer MSE (~48 s) + compositor. En esta
  Skylake `vainfo` no expone VA-API para VP9/AV1 (`msdkvp9dec` falla); H.264 comprime peor
  (trade-off). Frente a CEF master 1080p60 (VP9 1146 MiB / AV1 1058 MiB) queda ~105–193 MiB
  por debajo en PSS. Documentado en `docs/EXPERIMENTOS.md`; sin merge a `master`. **185
  tests OK**.
- **2026-12-24 (PR #152 docs + rama `experiments/webkitgtk-linux` `4119b08`)**: **YouTube
  1080p60 real en display X11** medido en el X270: 1920×1080@60 VP9 + E-AC-3, 1 frame
  perdido de 503; **4 procs / 1102,6 MiB PSS / 1439,8 MiB RSS / 999,9 privada / 165,7 % de
  un núcleo / 0 vivos**. Comparado con CEF `master` misma máquina: 1080p60 VP9 1146 MiB
  PSS/123,6 % CPU; AV1 1058 MiB/162,6 %; reposo 423 MiB. En 1080p el PSS queda empatado
  (−43 MiB vs VP9, +45 MiB vs AV1) y el CPU es mayor; la ventaja de WebKitGTK sigue en
  reposo (~186–227 MiB vs 423 MiB). Documentado en `docs/EXPERIMENTOS.md`; sin merge a
  `master`. **185 tests OK**.
- **2026-12-24 (PR #151 docs + rama `experiments/webkitgtk-linux` `e4da38b`)**: **YouTube
  reproduce vídeo real** en la PoC WebKitGTK (Xvfb/llvmpipe): VP9 + Opus/E-AC-3,
  `playerState=1`, 0 frames perdidos; ABR eligió 480p30–720p60 (no 1080p/4K). Medición
  reproduciendo 480p30: 4 procs / 859,3 MiB PSS / 1151,9 MiB RSS / 94,4 % de un núcleo
  (llvmpipe) / 0 vivos al cerrar. Nuevos `--media-probe`, `--window-size` y
  `scripts/test-youtube-linux.py`. Audio audible sin verificar (sin servidor de audio);
  algunas cargas anónimas dieron `errorCode="auth"` (bot-check) y se resolvió reintentando.
  `docs/EXPERIMENTOS.md` actualizado; sin merge a `master`. **185 tests OK**.
- **2026-12-24 (PR #150 docs + ramas `experiments/webkitgtk-linux` y `experiments/wry-tauri`)**:
  **WebKitGTK Linux** (`1f2e31f`) con sondas JS de la fixture: H.264/AAC/VP9/AV1/HEVC por
  GStreamer OK, `mediaCapabilities` H.264/AV1 OK, WebGL2 con llvmpipe OK, cosméticos OK y
  **EME no disponible** (ni Widevine ni ClearKey; el build Ubuntu no expone
  `requestMediaKeySystemAccess`). **wry/Tauri Linux** (`4912ab9`) compilado y medido en Xvfb:
  binario 923 504 B, `example.com` y `--cycle-tabs` OK; `hide` 1/3/5 = 4/6/8 procs ·
  243,7/292,5/356,5 MiB PSS; `discard` 1/3/5 = 4 procs · ~227 MiB PSS · ~552 MiB RSS
  (ahorro 129,5 MiB PSS / 36 % con 5 pestañas); 0 vivos; CPU ~20–30 % de un núcleo por
  llvmpipe. `docs/EXPERIMENTOS.md` actualizado; sin merge a `master`. **185 tests OK**.
- **2026-12-24 (PR #149 docs + rama `experiments/webkitgtk-linux`)**: **release v0.2.3
  publicada** (run `51594338838`: Windows 12m53s + Linux 6m54s) con setup/portable Windows,
  Linux tar.gz + `.deb` y checksums; notas humanas en GitHub y README/CHANGELOG con tamaños y
  SHA-256 reales. **WebKitGTK Linux validado**: la PoC `experiments/webkitgtk-linux` (`94a2130`)
  compila y corre en Linux Mint 22.2 (WebKitGTK 2.52.6/GTK 3.24.41, Xvfb/llvmpipe) tras
  desambiguar `WebViewExt::settings`: fixture 3 procs/186,4 MiB PSS/3,6 % CPU/1063 ms;
  `example.com` 3/188,2 MiB/0,0 %/1154 ms; YouTube solo carga de página 4/789,9 MiB/19,3 %
  (playback sin verificar); 0 huérfanos; binario 678 784 B. `docs/EXPERIMENTOS.md` actualizado;
  pendiente matriz de códecs/DRM/atajos/GPU real. **185 tests OK**, CI verde.
- **2026-12-24 (PR #148)**: **release v0.2.3** con el rediseño Zen rústico y accesibilidad:
  tema Tierra/Óxido por defecto, barra nativa rework, popup nativo de Escudos + botones de
  estado configurables, pantalla completa HTML corregida, auditoría UIA y fixes de CI. Capturas
  actualizadas al nuevo diseño en español e inglés (`docs/capturas/despues-inicio-widgets-linux*.png`,
  `despues-temas-miniaturas-linux*.png` y `nuevo-*-rustico-windows.png`) y README con tabla de
  capturas Windows+Linux. **185 tests OK**, clippy y build release sin avisos.
- **2026-12-23 (rama `feat/accesibilidad-auditoria-gabriel-windows`, issue #109)**: **auditoría
  UIA real de la UI nativa y mejoras de accesibilidad**: auditoría con UI Automation sobre el
  exe release y perfil temporal. Hallazgos: (1) la barra de búsqueda oculta exponía su campo
  `Edit` «Buscar en la página» en el árbol UIA (aunque no enfocable) y el contador «Resultados
  de búsqueda» entraba en el orden de Tab; (2) el popup de Escudos exponía todas sus etiquetas e
  icono como botones enfocables, el foco al abrirlo se quedaba en el botón Escudos de la barra y
  Esc no lo devolvía; (3) las sugerencias de autocompletado no tenían nombre accesible
  localizado explícito ni estado de selección; (4) títulos de diálogos nativos de
  exportar/importar ajustes, historial y marcadores y sus filtros estaban fijos en español, y
  `sleeping_title` devolvía «Nueva pestaña» fijo; (5) el menú tenía puntuación final inconsistente
  (`Buscar en la página.` / `…`). Cambios: `native_ui.rs` quita la barra de búsqueda de la
  ventana al ocultarla y la readjunta con `add_child_view_at` + `layout()` al mostrarla (foco
  real en el campo, ausencia total en UIA al cerrar), hace no enfocables las etiquetas/iconos
  del popup y el contador de búsqueda, enfoca el primer botón accionable del popup al abrirlo y
  devuelve el foco a Escudos con Esc (`close_shields_popup_on_escape`), nombra las sugerencias
  con claves `nav.suggestion*` (incluye seleccionada/marcador) y marca ocultos no enfocables
  (`set_btn_visible`); `settings.rs`/`history.rs`/`bookmarks.rs` traducen títulos y filtros de
  diálogos; `state.rs` traduce el título de pestaña nueva dormida; `locales/{es,en,ru}.txt`
  actualizan claves nuevas y menú; helpers puros `tab_accessible_name`,
  `suggestion_accessible_name` y `suggestion_title` con 2 tests nuevos. **185 tests OK** (17 bin
  + 168 core), release sin avisos, `git diff --check` limpio; smoke UIA: barra buscar ausente al
  inicio y tras cerrar, al abrir el foco cae en su `Edit`, popup con etiquetas
  `focusable=False` y foco en «Desactivar globalmente», barra en inglés con Memory/Descargas
  (`status_buttons=always`) correctamente nombradas. **Pendiente**: CEF LabelButton no expone
  rol ni estados checked/selected (las etiquetas del popup siguen saliendo como `Button` no
  enfocables; el estado activo/selección va en el nombre accesible); validar sugerencias en vivo
  con teclado real (no se pueden teclear sin entrada sintética) y prueba final con lector de
  pantalla (NVDA/Narrator); sin PR/merge todavía.
- **2026-12-23 (PR #137)**: **registro de experimentos y test de `status_buttons`**:
  `docs/EXPERIMENTOS.md` centraliza las ramas `experiments/*` (WebView2, WebKitGTK Linux,
  wry/Tauri, Servo, egui), criterios de comparación con CEF y estado de los avances de
  subagentes; README enlaza el documento. Test en `settings.rs` para `status_buttons`
  (`always`/`never`/inválido/reset y enlaces en Ajustes). **183 tests OK** (15 bin + 168 core).
- **2026-12-23 (PR #136)**: **popup de Escudos más compacto y botones de estado
  auto-ocultables**: popup rediseñado (344 px, borde cálido, cabecera con icono, tarjeta de
  estadísticas con total y desglose alineado, resumen global, botón principal del sitio,
  enlaces fantasma Global/Reiniciar/Ver página completa; altura ~300 px). Nuevo
  `Config::status_buttons` (`auto|always|never`, por defecto `auto`): los botones Memory Saver
  y Descargas se ocultan si no hay actividad (pestañas dormidas/RAM liberada o descargas) y
  solo aparecen cuando hay algo; en Ajustes → Navegación se elige **Automático / Siempre
  visibles / Ocultar**. Normalización `normalize_status_buttons`, `KNOWN_CONFIG_KEYS`,
  `apply_query_to`, serialización y claves es/en/ru (`settings.status_*`,
  `shields.popup_global_on/off`). **182 tests OK**, release sin avisos; verificado con PrintWindow
  (barra sin botones vacíos y popup nuevo) y UIA.
- **2026-12-23 (PR #135)**: **popup nativo de Escudos** (overlay CEF Views) en vez de abrir una
  pestaña al pulsar el botón Escudos: muestra sitio activo y estado, bloqueados en el sitio,
  desglose por categoría traducido (`shields.cat_*`), total global, y acciones para
  activar/desactivar en el sitio o globalmente, **Ver página completa** (`shields.open_page`
  en es/en/ru) y **Reiniciar contadores**. Se abre/cierra con el botón (overlay `DockingMode::CUSTOM`
  bajo la toolbar), Esc lo cierra (`handle_key` y `WindowDelegate`), acciones aplican con
  `shields_page::handle_action` y reconstruyen el popup; se cierra al abrir menú, cambiar de
  acción o entrar en pantalla completa. `NativeUi.shields_popup` guarda el `OverlayController`.
  **181 tests OK**, release sin avisos; verificado con UIA (invocar botón) + captura PrintWindow
  (abre, muestra datos y cierra con segundo clic).
- **2026-12-23 (PR #134)**: **rework de la barra nativa**: se quita el botón de Ajustes (engranaje)
  duplicado (Ajustes sigue en el menú ☰ y en el chip de Memory Saver) y el orbe duplicado de la
  barra de pestañas (el logo ya está en la barra de título; «+» crea pestaña). Pestañas de
  38 px sin franja de 7 px, solo línea divisoria de 1 px; toolbar de 46 px con iconos
  fantasma (fondo igual a la barra, hover/pressed cálidos) en vez de chips rectangulares,
  campo de dirección más protagonista, iconos en crema/taupe (fuera el azul frío), textos y
  contadores compactos (120/56/116 px), pestaña activa tintada al 20 % con el acento; menú
  anclado a `y+86`; `win_chrome` con caption/borde cálidos; icono `Gear` retirado. **181 tests
  OK**, release sin avisos; captura revisada con `PrintWindow`.
- **2026-12-23 (PR #133)**: **pantalla completa HTML (YouTube) arreglada**: `TabDisplayHandler`
  implementa `on_fullscreen_mode_change` y emite `EngineEvent::FullscreenChanged`; en la pestaña
  activa, `native_ui::set_web_fullscreen` oculta pestañas, franja/divisor, toolbar, buscar,
  sugerencias y marcadores, pone la ventana en pantalla completa (`set_fullscreen(1)`) y al
  salir restaura la UI y la barra de marcadores. `NativeUi` guarda gap/divisor y `AppState`
  `web_fullscreen`. Verificado por CDP con un botón `requestFullscreen()` real: el viewport
  pasa de 1266×752 a 1536×864 y vuelve al salir. **181 tests OK**, release sin avisos.
- **2026-12-23 (PR #132)**: **pase visual Zen rústico, fase 2: barra nativa y páginas internas
  restantes**: colores de la barra/menú en `src/native_ui.rs` (ventana `#0f0d0b`, tabstrip
  `#12100d`, toolbar `#1a1612`, campo `#221d18`, hover/pressed cálidos, textos crema/lino,
  divisor `#302820`) y tinte de pestaña activa con el acento; Marcadores, Historial, Escudos,
  Contraseñas, Perfiles, Actualizaciones y Privacidad pasan a superficies planas cálidas
  (botones sólidos con `--accent`/`--accent-contrast`, entradas en `--surface`, inputs en
  `--surface-2`, badges planos, barras sólidas, avisos con `--success`, radios 8–10 px, sin
  degradados ni sombras). **181 tests OK** (167 core + 14 bin), release y clippy sin avisos.
  Sin release ni anuncios publicados (decisión: probar antes).
- **2026-12-23 (PR #131)**: **pase visual Zen rústico (fase 1: landing, Nueva pestaña, Ajustes,
  Paleta, Descargas y Juegos)**: nuevos defaults **acento `rust` (Óxido) + fondo `tierra`**
  (`Config`, `ACCENTS`, `BACKGROUNDS`, normalización y etiquetas es/en/ru); `BASE_CSS` pasa a
  superficies planas cálidas (sin glows, degradados en títulos/tarjetas/botones ni sombras),
  radios 12 px y tipografía sobria; Nueva pestaña con accesos neutros, widgets planos y
  botones sólidos; Ajustes con sidebar/tarjetas planas y miniaturas sin brillo; Paleta plana;
  barra de progreso de Descargas con `--accent`; Juegos con colores del tema; subtítulo del
  inicio aclara «Interfaz en Rust · motor Chromium». README: titular «Interfaz nativa en Rust
  sobre CEF/Chromium», capturas nuevas `nuevo-inicio-rustico-windows.png` y
  `nuevo-ajustes-apariencia-rustico-windows.png`. **181 tests OK** (167 core + 14 bin), release
  y clippy sin avisos. Siguiente fase visual: barra nativa/menú y páginas internas restantes.
- **2026-12-22 (PR #130)**: **release v0.2.2 publicada** con job Linux nuevo:
  https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.2
  (2026-12-23T01:19Z; run `51214987758`: Windows 12m25s + Linux 10m23s, todos los pasos OK).
  Assets: `JupiterRust-setup-0.2.2.exe` (144 716 879 B, sha256 `466e0ce5…11e7c7`),
  `JupiterRust-0.2.2-portable.zip` (198 980 378 B, sha256 `6b42ce67…9fec0a`),
  `JupiterRust-0.2.2-linux-x64.tar.gz` (388 026 520 B, sha256 `aeccb386…bd13dc2`),
  `JupiterRust-0.2.2-linux-x64.deb` (271 295 128 B, sha256 `33462cbf…51eda60`) y checksums.
  Incluye `.deb` con `.desktop`/icono, presets de tema traducidos es/en/ru, `<html lang>`
  correcto, landing/guía de pruebas/divulgación de IA y capturas en inglés. Release notes
  humanas editadas; README/CHANGELOG/TESTING/LANZAMIENTO/ESTADO/PLAN actualizados. **181 tests
  OK**, clippy y build release sin avisos.
- **2026-12-22 (PR #128)**: **i18n de presets de tema + `lang` del HTML + capturas en inglés**:
  `page_theme::page_start_config` emite `<html lang="<cfg.lang()>">` (antes fijo `es`);
  Ajustes traduce nombre y descripción de los 10 presets de tema con claves
  `theme.<id>.name`/`.description` en es/en/ru (respaldo en JSON); test nuevo en
  `settings.rs` (en/ru y `lang`), **181 tests OK** (167 core + 14 bin), clippy y build release
  sin avisos. Capturas reales en CEF con `language=en` añadidas:
  `docs/capturas/despues-inicio-widgets-linux-en.png` y
  `docs/capturas/despues-temas-miniaturas-linux-en.png`; README documenta «Cómo se hizo»
  (asistencia intensiva de IA con revisión/pruebas humanas) y enlaces a capturas en inglés.
- **2026-12-22 (PR #127)**: **empaquetado `.deb` Linux + `.desktop` e icono**:
  `assets/jupiter-rs.desktop` validado con `desktop-file-validate`;
  `scripts/package-linux.sh` genera además `JupiterRust-<v>-linux-x64.deb` (runtime CEF en
  `/usr/lib/jupiter-rs`, wrapper `/usr/bin/jupiter-rs`, `.desktop`, icono 256 px, docs,
  `Depends` GTK/NSS/X11/ALSA, `md5sums`, xz) e incluye su hash en `SHA256SUMS-linux.txt`.
  Probado localmente: `.deb` 271 207 072 B (0.2.1), `dpkg-deb --info/--contents/-x` OK y
  arranque desde extraído en Xvfb (`Nueva pestaña`, datos en XDG, 0 huérfanos). Job Linux de
  `release.yml` sube también `.deb` + checksum. **180 tests OK**, clippy y build release sin
  avisos, `git diff --check` limpio. Las English screenshots y la traducción de
  nombres/descripciones de temas + `lang` del HTML van en el siguiente bloque.
- **2026-12-22 (PR #125)**: **preparación del lanzamiento beta**: README convertido en landing
  (aviso beta/experimental y «no es 100 % Rust ni motor propio», tabla de descargas
  Windows/Linux con enlaces directos, captura real de temas en Linux/CEF, sección ¿Quieres
  ayudar?); nueva guía `docs/TESTING.md` (prueba de 10–15 min, credenciales falsas, cómo
  reportar y límites conocidos); `docs/LANZAMIENTO.md` reescrito con orden de canales (amigos →
  r/rust → Mastodon/X → comunidades hispanas → r/browsers/r/Windows/r/linux y Show HN más
  adelante) y posts listos y honestos en ES/EN. Sin cambios de código; `git diff --check`
  limpio; docs sin referencias a proyectos privados.
- **2026-12-22 (PR #123)**: **release Linux x64**: `scripts/package-linux.sh` empaqueta
  `JupiterRust-<v>-linux-x64.tar.gz` con binario, runtime CEF (`libcef.so`, paks, locales,
  SwiftShader/Vulkan), `jupiter-rs.sh` (fija `LD_LIBRARY_PATH`), `portable.txt` (datos en
  `./data`), README/LICENSE/aviso/icono y `SHA256SUMS-linux.txt`. Asset subido a v0.2.1:
  `JupiterRust-0.2.1-linux-x64.tar.gz` (387 959 860 B, SHA-256
  `94c7ffe313791ce0fbfff6b6c5e1c8dfcca88511d7b7fd8cb6e18ee462dd1666`). Validado desde el
  tar extraído en Xvfb aislado sin `LD_LIBRARY_PATH` externo: título «Nueva pestaña», segunda
  instancia rc=0 abre «Ajustes», datos en `<extraído>/data` y nada en `$HOME`. Workflow de
  release añade job Linux x64 (`needs: windows`) que corre tests, empaqueta, sube artifact y
  publica el asset en la release (para próximas versiones).
- **2026-12-22 (PR #120–#122)**: **release v0.2.1 publicada**:
  https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.1 (2026-12-23T00:19Z)
  con `JupiterRust-setup-0.2.1.exe` (144 714 833 B, SHA-256
  `d12b385e2265504c7dbf682e796be3e980098fd53ad3bec42b2db324cdd2d80c`),
  `JupiterRust-0.2.1-portable.zip` (198 973 531 B, SHA-256
  `201f20e143b2022f85b66751a793e1176afc9960ca5ad001ded40272914c592b`) y `SHA256SUMS.txt`.
  Bump 0.2.1 + CHANGELOG en PR #120 (`Cargo.toml`, `jupiter-core`, `Cargo.lock`, `.iss`).
  Dry-run `51203652876` OK (5m49s); el primer run del tag `51204744563` falló al empaquetar
  porque `Swatinem/rust-cache` con `cache-targets: true` limpiaba `target\release\libcef.dll`
  al guardar la caché y el run siguiente restauraba fingerprints frescos sin runtime CEF; PR
  #121 lo corrige con `cache-targets: false` y el run `51205208235` publicó en 9m43s (todos
  los pasos OK, digests de GitHub coinciden con el archivo). Validación GUI Linux en Xvfb
  aislado: 11/11 páginas internas/externas abiertas por segunda instancia (Nueva pestaña,
  HTTP local, Ajustes, Descargas, Historial, Privacidad, Perfiles, Contraseñas,
  Actualizaciones, Juegos y Escudos), captura CDP de Ajustes→Apariencia con 11 miniaturas de
  temas visibles en CEF, instancia única socket 0600 rc=0 y 0 huérfanos. **180 tests OK**,
  clippy `-D warnings` y build release sin warnings; docs release en PR #122.
- **2026-12-22 (PR #119)**: **fix crítico de arranque en Linux con `ring` (y prueba GUI real
  del socket Unix)**. `ring` (bóveda de contraseñas, PR #72) mete `libc` como dependencia
  nativa; sus atributos `#[link]` emiten `-lc -lm -lrt -lpthread` antes de `-lcef` y dejan
  `libc.so.6` delante de `libcef.so` en `DT_NEEDED`. Entonces `CefInitialize` aborta con
  «close symbol missing» (`scoped_file_linux.cc` hace `dlsym(RTLD_NEXT, "close")` y no
  encuentra libc detrás de libcef); afectaba a cualquier build Linux de `master` desde #72
  (no lo detectaban los tests unitarios ni el CI). `build.rs` emite ahora
  `cargo:rustc-link-lib=dylib=cef` en Linux para que `libcef.so` sea el primer NEEDED, y el
  CI Linux comprueba el orden con `readelf`. Verificado en Xvfb aislado con release normal:
  arranca, socket Unix `jupiter-rs-<hash>.sock` con permisos `600`, 1 pestaña inicial, segundo
  proceso `jupiter-rs <url>` sale con rc=0 y la instancia viva abre la pestaña «Segunda
  Instancia» (2 páginas CDP) con 11 procesos hijos; limpieza sin huérfanos. **180 tests OK**,
  clippy `-D warnings` sin avisos, build release sin warnings, `git diff --check` limpio.
- **2026-12-22 (PR #118)**: **CI con clippy `-D warnings` y 0 avisos**: limpieza en todo el
- **2026-12-22 (PR #118)**: **CI con clippy `-D warnings` y 0 avisos**: limpieza en todo el
  workspace (`cargo clippy --release --locked --all-targets -- -D warnings`): ifs colapsados
  con let-chains, struct update syntax en tests (`..Config::default()`), alias
  `config::PageWithState`, `filter_map`→`map` en `palette`/`shields_page`, allows puntuales
  documentados (`too_many_arguments` en el trait de descargas y `ring_arc`, `dead_code` de
  `pipe_name_for_dir` fuera de Windows) e indentación doc en `passwords.rs`. Se conserva
  `get_raw() as u32` con `#[allow(clippy::unnecessary_cast)]` en `client.rs` porque
  `PermissionRequestTypes::get_raw()` devuelve `i32` en Windows MSVC y `u32` en Linux (lo
  detectó la revisión independiente del subagente). Workflow CI añade job/steps de Clippy en
  Linux y actualiza `actions/checkout` y `actions/upload-artifact` a `v7` (sin avisos de Node
  20); release workflow también. **180 tests OK**, `cargo clippy --release --locked
  --all-targets -- -D warnings` sin avisos, build release sin warnings, `git diff --check`
  limpio.
- **2026-12-22 (PR #117)**: **miniaturas ricas de temas en Ajustes**: cada preset (y
  «Ninguno») muestra una mini-ventana CSS con barra de ventana, título, líneas y botón en sus
  colores reales, con fondo/brillo por preset y contraste cuidado también en temas claros
  (Pergamino, Azul Hielo, Solarizado). Cero imágenes/bytes extra, `THEME_MINI` + CSS en
  `settings.rs`, tarjetas más anchas (238 px) y hover con elevación. Test de render ampliado
  (11 miniaturas, estructura mini-bar/mini-pill). **180 tests OK**, `cargo build --release
  --locked` sin warnings, `git diff --check` limpio. Revisado con captura headless de
  Ajustes en modo oscuro y con preset Pergamino activo.
- **2026-12-22 (PR #116)**: **CI Windows en verde**: el test
  `passwords::tests::query_actions_parse_without_touching_disk` dependía del locale del
  sistema y fallaba en MSVC (resolvía inglés esperando «bloqueada»); fija ahora español e
  inglés con `apply_action_lang`. Runs de CI Linux+Windows OK.
- **2026-12-22 (PR #115)**: **i18n fase 4 completada: Actualizaciones y Juegos** en es/en/ru.
  Actualizaciones: página (cabecera, tarjetas, pista), JS vía `js_bundle` (búsqueda,
  resultados, descarga/instalar, SHA-256/certutil, errores), páginas de progreso/resultado,
  avisos del aplicador y errores de dominio (`parse_release_lang`/`download_latest_lang`);
  `src/update.rs` usa el idioma activo en avisos, diálogo y errores. Juegos: cabecera,
  pestañas, tarjetas, pistas, botones, estados y texto del canvas con `games.*`/`games.js.*`.
  Claves `update.*` y `games.*` en es/en/ru y tests de render en inglés/ruso. **180 tests OK**
  (14 bin + 166 core), release sin warnings. Todas las superficies de la app quedan en es/en/ru.
- **2026-12-22 (PR #114)**: **i18n fase 4: Contraseñas** en es/en/ru: página de la bóveda
  (crear/desbloquear, añadir, guardadas, entradas con Mostrar/Copiar/Eliminar, subtítulos por
  estado y pistas), JS vía `js_bundle` (validaciones del maestro, Copiada,
  Mostrar/Ocultar), avisos de `apply_action_lang`, errores de dominio
  (`create_lang`/`unlock_lang`/`add_lang`/`remove_lang`/`parse_csv_lang`/`import_csv_*_lang`) y
  avisos/diálogo/filtros de importación en `src/passwords.rs`; claves `passwords.*` y test en
  inglés/ruso. **178 tests OK** (14 bin + 164 core), release sin warnings. Pendiente i18n
  fase 4: Actualizaciones y Juegos.
- **2026-12-22 (PR #113)**: **i18n fase 4 (Perfiles) y textos para Reddit/Facebook**:
  `profiles.rs` traduce página (subtítulo con activo, tarjeta, badge, carpeta principal,
  Usar/Renombrar/Eliminar con confirmaciones, crear perfil y pista) y avisos/errores de
  `apply_query_lang`/`*_lang` (crear, renombrar, eliminar, cambiar, guardado y validaciones);
  claves `profiles.*` en es/en/ru y test en inglés/ruso. `docs/LANZAMIENTO.md` añade textos y
  consejos para **Reddit** (inglés) y **Facebook** (español). **177 tests OK** (14 bin + 163
  core), release sin warnings. Pendiente i18n fase 4: Contraseñas, Actualizaciones y Juegos.
- **2026-12-22 (PR #112)**: **seguimiento de códecs/DRM y fallback de navegador del sistema**:
  `docs/CODECS.md` con el estado (AV1/VP9/Opus/MP3 sí; H.264/AAC/HEVC y DRM no en CEF oficial),
  impacto por webs y alternativas gratuitas (WebView2/Edge, issue CEF #3559 de decoders del
  SO, builds de CEF de terceros con códecs, compilación propia y licencias, fallback, Servo) y
  rutina de revisión. En el menú ☰ se añade **Abrir en el navegador del sistema**
  (`menu.open_system`, `browser::open_active_in_system`) para abrir la URL activa en Edge/Chrome
  cuando la web necesite H.264/AAC/DRM. **176 tests OK**, release sin warnings.
- **2026-12-22 (limpieza de ramas)**: activado **Automatically delete head branches**
  (`delete_branch_on_merge=true`) y borradas en GitHub las **104 ramas de PRs mergeados**;
  quedan solo `master` y las 5 ramas `experiments/*` (trabajo no fusionado: `servo-shell`,
  `servo-clean-build-gabriel-linux`, `webview2-windows`, `egui-shell`,
  `cef-flags-gabriel-linux`). Los PRs y commits siguen en el historial de `master`. También se
  podan las ramas locales ya mergeadas.
- **2026-12-22 (PR #111, docs)**: **código de conducta y seguridad de comunidad**: se añade
  `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1, adaptado, enlazado en README y CONTRIBUTING)
  y se documenta la seguridad activada en GitHub: private vulnerability reporting, Dependabot
  alerts + security updates, secret scanning/push protection y security policy; Code scanning
  (CodeQL) queda pendiente por el coste de compilar Rust + CEF. Sin cambios de código Rust.
- **2026-12-22 (PR #110, docs)**: **preparación del lanzamiento beta**: README con aviso de
  Windows SmartScreen (instalador sin firma) y enlace a **GitHub Discussions** (activadas; con
  discusión de bienvenida
  [#103](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions/103)), plantilla
  de issues enlazando Discussions, issues de roadmap abiertos
  ([#104](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/104) i18n fase 4,
  [#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105) firma,
  [#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106) H.264/AAC/DRM,
  [#107](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/107) GUI Linux,
  [#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108) arrastrar
  pestañas, [#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109)
  accesibilidad) y plan/textos de lanzamiento en `docs/LANZAMIENTO.md`. Sin cambios de código
  Rust.
- **2026-12-22 (PR #102)**: **barra más cuidada e i18n fase 3**. Barra: separación
  pestañas/toolbar de 7 px + línea divisoria de 1 px (`0xFF1B2238`), toolbar con padding 16/8,
  pestañas con spacing 4 y padding lateral 12. i18n es/en/ru: **Privacidad** (página y avisos
  de borrado en `src/privacy.rs`), **Escudos** (página completa, categorías de bloqueo
  `shields.cat_*`), **Historial** (importación, contadores, fecha localizada) y **Marcadores**
  (importación HTML, vacío y JS); claves `privacy.*`/`shields.*`/`history.*`/`bookmarks.*`,
  tests de render en inglés y ruso. **176 tests OK** (14 bin + 162 core), release sin
  warnings. Pendiente i18n fase 4: Contraseñas, Perfiles, Actualizaciones y Juegos.
- **2026-12-22 (PR #101)**: **barra tipo Brave, menú principal ☰ y Ajustes con barra lateral y
  buscador**. `native_ui.rs`: pestañas en franja de 42 px + separador de 6 px + toolbar de
  58 px con `inside_border_horizontal_spacing 14`, `inside_border_vertical_spacing 7` y
  `between_child_spacing 8`; botón ☰ con `Icon::Menu` que abre un `MenuModel` nativo anclado
  bajo la barra (Nueva pestaña, privada, Historial, Marcadores, Descargas, Contraseñas,
  Perfiles, Escudos, Actualizaciones, Buscar, Imprimir…, Configuración, Acerca de, Salir),
  comandos despachados con `DeferredMenuAction`; `browser::print_active()`. `settings.rs`
  (core): `SECTIONS`, `normalize_section`, `render_page_with_section`, `page_url_with_section`,
  layout con sidebar + buscador + secciones (solo la activa visible), filtro JS de filas y
  tarjetas, `Sin resultados`, y JS que añade `#view=<sección>` a los enlaces `set?…`;
  `src/settings.rs` guarda `LAST_VIEW` al aplicar la acción para recargar en la misma sección
  (también al cambiar idioma). Claves i18n nuevas en es/en/ru. **173 tests OK** (14 bin + 159
  core), release sin warnings; smoke CDP + capturas revisadas: Ajustes con sidebar y búsqueda
  (`https` → Escudos; `zzzz` → sin resultados), Idioma → English recarga en sección `idioma`
  con sidebar en inglés y vuelve a es/inicio; barra y menú ☰ verificados visualmente.
- **2026-12-22 (PR #100)**: **i18n fase 2: Nueva pestaña y Paleta** en es/en/ru. `newtab.rs`
  traduce todo el HTML (título, banner privado, buscador, reloj, Pomodoro, sonidos, clima,
  fondo y atajos) y el JS dinámico (fecha con locale, tooltips de segundos, estados de Pomodoro,
  nombres de sonidos, códigos y errores del clima, máx/mín, idioma del geocoding) vía
  `window.__JUPITER_I18N`; `palette.rs` traduce cabecera, grupos, las 16 acciones (claves en
  `ACTIONS`), pills, estado vacío, ayuda de teclado, fila «Abrir/Buscar» y contador; `i18n.rs`
  añade `js_string`/`js_bundle`; `page_theme.rs` añade `accent_label`/`background_label`.
  **172 tests OK** (14 bin + 158 core), release sin warnings; smoke CDP con perfil temporal:
  Nueva pestaña en inglés (`New tab`, `Focus 25`, `Start`, `Rain`, `OLED black`, tooltip
  `Click to show seconds`) y ruso (`Новая вкладка`, `Фокус 25`, `Начать`, `Дождь`,
  `Вторник, 22 декабря 2026 г.`). Pendientes i18n: Historial, Marcadores, Escudos, Privacidad,
  Contraseñas, Perfiles, Actualizaciones y Juegos.
- **2026-12-22 (PR #99)**: **identificación como Google Chrome (WhatsApp/Meta)**: CEF 158 envía
  `User-Agent` Chrome puro pero `Sec-CH-UA`/`navigator.userAgentData.brands` sin «Google
  Chrome». `src/client.rs` reescribe `Sec-CH-UA` y `Sec-CH-UA-Full-Version-List` en
  `AdblockHandler::on_before_resource_load` con `"Google Chrome";v="158", "Chromium";v="158",
  "Not_A Brand";v="24"` (constante `CHROME_MAJOR`, a actualizar con el major de `cef`), y
  `src/app.rs` inyecta `CHROME_UA_DATA_SCRIPT` en `on_context_created` (todos los marcos, antes
  de los scripts de la página) para que `navigator.userAgentData` (brands, platform, mobile,
  `getHighEntropyValues`, `toJSON`) incluya Google Chrome con la versión real del UA. **167
  tests OK** (14 bin + 153 core), release sin warnings; smoke con servidor local de eco de
  cabeceras (Sec-CH-UA y navigator con Google Chrome 158) y **WhatsApp Web** cargando la
  pantalla de inicio de sesión (`Scan to log in`, `Log in with phone number`) sin aviso de
  navegador no compatible (no se probó login real con cuenta; único error de consola: storage
  bucket persistence denied, no bloqueante). Documentado en README (fallo CEF #23).
- **2026-12-22 (PR #98)**: **i18n escalable es/en/ru** con detección automática de variantes del
  locale: `crates/jupiter-core/src/i18n.rs` (`Lang`, `LANGUAGES`, `match_locale`/`resolve`,
  `system_locale` con `GetUserDefaultLocaleName` en Windows y `LC_ALL`/`LC_MESSAGES`/`LANG` en
  Unix, `t`/`tf` con cascada idioma → inglés → español → clave, `active`/`set_active`),
  catálogos `crates/jupiter-core/locales/{es,en,ru}.txt` con test de paridad de claves y
  placeholders, `Config.language` (`language=auto|es|en|ru`, `Config::lang()`) y selector en
  Ajustes. Traducidos: barra nativa completa (tooltips/nombres UIA/pestañas/búsqueda), menú
  contextual, página de Ajustes (avisos de exportar/importar incluidos) y página de Descargas
  (estados, botones, tooltips y avisos). Las demás páginas siguen en español por ahora (guía y
  cobertura en `docs/I18N.md`). **167 tests OK** (14 bin + 153 core), release sin warnings;
  smoke CDP + UIA: Ajustes/Descargas en inglés (`Settings`/`Downloads`) y ruso
  (`Настройки`/`Загрузки`), barra UIA en inglés (`Back (Alt+Left)`, `Reload page (F5 / Ctrl+R)`,
  `Memory Saver: 0 sleeping tabs, ~0 MB freed (open Settings)`) y ruso; `config.txt` guarda
  `language=`.
- **2026-12-22 (PR #97, docs)**: se corrige el tono de la limpieza de mantenimiento (PR #94) para
  dejar la puerta abierta: **Yeison** (`@Omegaiso`, colaborador con permiso de escritura) y
  **Tarek** (`@tbarreto`) son amigos del proyecto y bienvenidos a aportar cuando quieran; por
  ahora no hay commits suyos ni áreas asignadas. Se actualizan `CONTRIBUTING.md`, `.github/CODEOWNERS`
  (comentario de bienvenida), `docs/MAPA.md` y `AUTHORS.md`. Sin cambios de código Rust.
- **2026-12-22 (PR #96)**: **pausar, reanudar y cancelar descargas** desde la página Descargas:
  `DownloadState::Paused` (`Pausada`), `DownloadAction::{Pause,Resume,Cancel}(id)`, botones
  Pausar/Cancelar en curso y Reanudar/Cancelar en pausa, `mark_paused`/`mark_canceled` para
  reflejar el cambio al instante, `update_download(..., paused)` con `DownloadItem::is_paused()`
  y `DownloadItemCallback` guardado por id en un `thread_local` de `src/downloads.rs` (hilo UI
  de CEF) y liberado al completar/interrumpir/cancelar. El tooltip separa pausadas de «en
  curso» y `summary()` no cuenta las pausadas como activas. **160 tests OK** (14 bin + 146
  core), release sin warnings. Smoke real con servidor HTTP local lento (24 MB, 64 KB/100 ms) y
  CDP: Descargando → Pausar (aviso «Descarga pausada: grande.bin», estado PAUSADA, archivo sin
  crecer 5 570 560 → 5 570 560 B) → Reanudar (estado DESCARGANDO, archivo crece a 9 043 968 B) →
  Cancelar (aviso, estado CANCELADA, sin botones de pausa/reanudar y archivo parcial borrado).
- **2026-12-22 (PR #95)**: **nombres accesibles en la barra nativa** (UIA): `set_accessible_name`
  en todos los botones nativos, pestañas (`Pestaña activa/dormida: … (privada)`), cerrar
  pestaña, marcadores de la barra y resultados de búsqueda, con actualización dinámica de
  Memory Saver/Descargas/Escudos/marcador/búsqueda; smoke UIA con 14 botones con nombre legible.
  **159 tests OK** (14 bin + 145 core), release sin warnings.
  **GPU en Windows**: aceleración por hardware activa por defecto en `master` (sin
  `--disable-gpu`); solo se añade `--disable-direct-composition` (workaround del crash-loop del
  GPU proceses en AMD Victus). Verificado en vivo con CDP `SystemInfo.getInfo`:
  `ANGLE (AMD, AMD Radeon(TM) Graphics … Direct3D11)`, `skiaBackendType=GraphiteDawnD3D11`,
  GPUs AMD Radeon Graphics + RX 6550M; decodificación HW AV1/VP9/4K medida en BENCHMARK. En
  Linux se pasan `AcceleratedVideoDecodeLinuxGL`, `VaapiIgnoreDriverChecks` e
  `ignore-gpu-blocklist` (el ThinkPad HD 520 no tiene perfiles VA-API VP9/AV1 y CEF oficial no
  trae H.264/AAC).
- **2026-12-22 (PR #94)**: **release v0.2.0 publicada** con el workflow automático: dry-run
  `51128072629` OK (14m51s) y tag `v0.2.0` → run `51131407741` OK (6m24s, todos los pasos
  incluida la publicación). Release:
  https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0 con
  `JupiterRust-0.2.0-portable.zip` (198 751 295 B, SHA-256 `bc244b820e5f95b1efa3c4621b08e132b6552f5f6f09fc306ff4d3120d231c37`),
  `JupiterRust-setup-0.2.0.exe` (144 636 186 B, SHA-256 `af7a18fb597e854c65d8a44a8c85ed16d167da8fa1de482f116eb47033bf0b95`)
  y `SHA256SUMS.txt` (coincide con los digests de GitHub; incluye LICENSE/THIRD-PARTY-NOTICES
  y `master` con JRAL-1.0 + AUTHORS/CITATION). Docs actualizadas; **159 tests OK**. Además se
  limpia `CONTRIBUTING.md`, `.github/CODEOWNERS`, `docs/MAPA.md` y README: por ahora **solo
  Gabriel mantiene el proyecto** (sin dueños de área Yeison/Tarek; se quita `@tbarreto` de
  CODEOWNERS); se aclara que un permiso de escritura en GitHub no implica autoría.
- **2026-12-22 (PR #93)**: **autoría y citación**: `AUTHORS.md` (Gabriel Molletones,
  @gabrielmolletones19-star, repo) y `CITATION.cff` (CFF 1.2.0, para «Cite this repository» de
  GitHub) + línea de autor en README. Refuerza la prueba pública de autoría para portafolio y
  la atribución exigida por JRAL-1.0. Sin código Rust: **159 tests OK** (14 bin + 145 core).
- **2026-12-22 (PR #92)**: **Jupiter Rust Attribution License 1.0 (JRAL-1.0)** sustituye a MIT:
  permite uso comercial/derivados pero exige **atribución visible** a Jupiter Rust / Gabriel
  Molletones («Basado en Jupiter Rust — © 2026 Gabriel Molletones» en «Acerca de»/«Créditos»,
  documentación o marketing; permiso aparte para usos sin atribución visible). `LICENSE` nuevo,
  `license-file` en ambos `Cargo.toml` (`cargo metadata --locked` → `license_file`), README
  (badge y sección de licencia), `THIRD-PARTY-NOTICES.md`, `CONTRIBUTING.md`, plantilla de PR,
  `CHANGELOG.md`, `REFERENCIA-YTM-RS.md` y `package-windows.ps1` (copia `LICENSE` +
  `THIRD-PARTY-NOTICES.md` al paquete). **159 tests OK** (14 bin + 145 core), release sin
  warnings, `git diff --check` limpio. Nota: licencia personalizada, no OSI/SPDX.
- **2026-12-22 (PR #91)**: **versión 0.2.0 + `CHANGELOG.md`**: `Cargo.toml`,
  `crates/jupiter-core/Cargo.toml` y `Cargo.lock` a `0.2.0`; instalador por defecto `0.2.0`;
  `CHANGELOG.md` con v0.2.0/v0.1.0; badge de release en README; **159 tests OK** (14 bin + 145
  core), `build --release --locked` sin warnings; el tag `v0.2.0` dispara `.github/workflows/release.yml`
  para publicar portable + instalador + `SHA256SUMS.txt`.
- **2026-12-22 (PR #90)**: **workflow de release automática** (`.github/workflows/release.yml`):
  tags `v*` o `workflow_dispatch` (`tag` opcional, `publish` por defecto `false` = dry-run);
  valida `v<Cargo.toml>` contra el tag, tests + build release, Inno Setup 6 vía Chocolatey,
  `package-windows.ps1 -SkipBuild -Installer` (falla si no hay instalador), `SHA256SUMS.txt`,
  artifact de 14 días y publicación con `gh release create --generate-notes` si `publish=true`;
  añadidas capturas al README. **159 tests OK** (14 bin + 145 core), sin cambios de código
  Rust; dry-run de validación tras merge en `docs/BENCHMARK.md`.
- **2026-12-22 (PR #89)**: **licencia MIT y preparación para la comunidad**: `LICENSE` (MIT,
  2026 Gabriel Molletones), `license`/`repository` en ambos `Cargo.toml`,
  `THIRD-PARTY-NOTICES.md`, `SECURITY.md`, plantillas de issue/PR en `.github/`, secciones
  «Feedback, errores y comunidad» y «Licencia» + badges CI/MIT en README, `CONTRIBUTING.md`
  con sección de comunidad y `docs/REFERENCIA-YTM-RS.md` actualizado. Sin cambios de código
  Rust: **159 tests OK** (14 bin + 145 core), `master` listo para recibir feedback/errores en
  GitHub Issues; release automática y firma siguen pendientes.
- **2026-12-22 (PR #88)**: **CI con GitHub Actions** (`.github/workflows/ci.yml`): jobs
  **Windows MSVC** (`scripts\build.cmd test/build --release --locked`) y **Linux x64**
  (`cmake`, `ninja-build`, `gcc`, `g++`, `clang` + `bash scripts/build.sh test/build
  --release --locked`) en push a `master`, PR y `workflow_dispatch`, con caché por SO,
  concurrencia y timeout 60 min. Gabriel autorizó el scope `workflow` con
  `gh auth refresh -h github.com -s workflow`; run `51122122689` **OK en ambos**: Windows
  2m27s, Linux 4m25s, **145 core + 14 bin tests OK y build release** (1er run Linux falló
  con exit 126 por bit ejecutable de `build.sh`, corregido con `bash`). Esto valida además que
  el código `cfg(unix)` del PR #83 compila y pasa tests en Linux (falta la prueba GUI en vivo
  de 2 instancias). `master` sigue con **159 tests** (14 bin + 145 core); CI solo añade workflow.
- **2026-12-22 (PR #87)**: **accesibilidad básica** en páginas internas: `focus-visible`
  global (outline con `--accent-text`), `prefers-reduced-motion` (animaciones/transiciones
  desactivadas) y `aria-label` en buscadores de Historial, Marcadores, Nueva pestaña, Paleta y
  allowlist de Escudos; **159 tests OK** (14 bin + 145 core), smoke CDP de etiquetas y CSS.
- **2026-12-22 (PR #86)**: **Solo HTTPS (HTTPS-only) opt-in**: `Config::https_only` +
  `https_upgrade_url` (reescribe `http://` público a `https://`; respeta localhost/redes
  locales), aplicado en `engine.rs::navigate` y `client.rs::on_before_browse`, con toggle
  «Solo HTTPS (HTTPS-only)» en Escudos; **158 tests OK** (14 bin + 144 core), smoke CDP
  (`http://example.com` → `https://example.com/`, `127.0.0.1` sigue http).
- **2026-12-22 (PR #85)**: **exportar e importar ajustes** desde Ajustes con diálogos nativos
  (`EXPORT_URL`/`IMPORT_URL`, `parse_import_text` ≤32 KB y claves conocidas,
  `write_export_file`/`read_import_file`, avisos escapados y enlaces en el pie); **156 tests
  OK** (14 bin + 142 core), smoke CDP con diálogos «Exportar ajustes (config.txt)» / «Importar
  ajustes (config.txt)» que abren y cierran con `WM_CLOSE` dejando Ajustes y la app viva.
- **2026-12-22 (PR #84)**: **aviso de modo incógnito en la nueva pestaña**: banner visible
  «Modo incógnito · Esta pestaña no guarda historial, cookies ni sesión al cerrarla. Las
  descargas sí se guardan en disco.» (`newtab::render_page_with_mode`/`page_url_for_mode`,
  `state::new_tab_url_for` con caché `priv`/`normal`, usado por `open_private_tab`,
  `Action::NewTab` y cambios de fondo en `newtab::handle_action`); **153 tests OK** (14 bin +
  139 core), smoke CDP (solo la pestaña privada muestra `.private-banner`) y captura
  `despues-incognito-aviso-windows.png`.
- **2026-12-22 (PR #83)**: **socket Unix para instancia única en Linux/macOS** (`single_instance.rs`: `UnixListener`/`UnixStream`, socket `jupiter-rs-<fnv1a>.sock` en `$XDG_RUNTIME_DIR` o temporal con permisos `0600`, payload compartido con Windows, socket huérfano eliminado al arrancar); **152 tests OK** (14 bin + 138 core), regresión Windows del named pipe OK (2.ª instancia sale en 41 ms); compilación Linux pendiente de máquina Linux. **CI con GitHub Actions queda bloqueado** porque el token de `gh` no tiene el scope `workflow` (no se pudo pushear `.github/workflows/ci.yml`; queda anotado).
- **2026-12-22 (PR #82)**: **modo incógnito real** con `RequestContext` CEF en memoria
  (`AppState.incognito_ctx`), abierto con `Ctrl+Mayús+N` o `Ctrl+K → Nueva pestaña privada`;
  `Tab.incognito` aísla cookies/`localStorage` (contexto compartido entre privadas y soltado al
  cerrar la última), no escribe historial/sesión/marcadores, no se duerme a disco, no usa la
  bóveda de contraseñas y los popups heredan el modo; pestaña marcada con `◐` y etiqueta «Nueva
  pestaña privada»; **151 tests OK** (13 bin + 138 core), smoke CDP real (aislamiento, historial,
  sesión, cookie privada persistente, contexto limpio al reabrir) y captura
  `despues-incognito-windows.png`.
- **2026-12-22 (PR #81)**: **reordenar pestañas** con `Ctrl+Mayús+Pág.Arriba/Abajo`
  (`Command::MoveTabLeft`/`MoveTabRight`) o desde la paleta («Mover pestaña a la
  izquierda/derecha»); `browser::move_active_tab` intercambia la activa con su vecina,
  refresca la barra y guarda `session.txt` al instante; **150 tests OK** (13 bin + 137 core),
  smoke CDP con 3 pestañas locales y captura `despues-reordenar-pestanas-windows.png`.
- **2026-12-22 (PR #80)**: página interna **Privacidad** (`https://jupiter.invalid/privacy`, tarjeta
  en Ajustes y acción en `Ctrl+K`) que borra historial, cookies CEF, caché HTTP (en caliente +
  marcador `clear-cache.flag` para `<datos>/cef/cache` antes de CEF al arrancar) y lista de
  descargas; Descargas añade **Abrir** / **Abrir PDF** con el visor del sistema, **Abrir
  carpeta** y **Vaciar lista** (`https://jupiter.invalid/downloads/...`); **149 tests OK**
  (13 bin + 136 core), smoke CDP real con cookie/historial/descarga y limpieza de caché al
  reiniciar; capturas `despues-privacidad-borrar-datos-windows.png` y
  `despues-descargas-abrir-windows.png`.
- **2026-12-22 (PR #77)**: instalador `JupiterRust-setup-0.1.0.exe` compilado con **Inno Setup
  6.7.3** (137,2 MB, 152,4 s) y probado en carpeta temporal; **release v0.1.0 publicada** en
  https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.1.0 con setup
  (143 879 582 B, digest `sha256:bad94eaf…c817d1`) y portable (197 743 476 B, digest
  `sha256:a03a8907…41be`); smoke real con GitHub («Estás al día» / «ya tienes la última versión»);
  **135 tests OK** (13 bin + 122 core). Madify analizado en `docs/REFERENCIA-YTM-RS.md`.
- **2026-12-22**: `master` en **`545f9be` (PR #76)** — presets de tema JSON embebidos
  (10 propios, `theme_preset`, Ajustes, precedencia `theme.conf` > preset > base),
  **135 tests OK** (122 core + 13 bin). `experiments/servo-shell` en **`1558324` (S5)**:
  **se queda en laboratorio, no se promociona**; S0–S4b completados y congelados como
  referencia (`s5/REPORT.md`). Todo subido a origin.
- `master` = PR #18 (`normalize_search_engine` en core, `e02722b`) sobre el PR #17 (**crate
  compartido `jupiter-core`**, `9da5f15`), el PR #16 (eventos neutrales de `EngineBackend`,
  `54a274a`), el PR #15 (primer slice de `EngineBackend`, `b0a6801`), el PR #14 (plan de
  ejecución), el PR #13 (**Descargas nativas**) y el PR #12 (**Memory Saver v3**); incluye
  los PRs #8–#18 (base anterior: PR #7 `Ctrl+K`). **77 pruebas unitarias OK** (66 bin + 11
  `jupiter-core`) y release Linux sin warnings. **Windows/MSVC validado en Victus el
  2026-12-21 (carril 0 cerrado)**: `scripts\build.cmd test --release --locked` 77 OK (workspace
  `jupiter-core` incluido), release sin warnings, y validación en vivo de inicio con
  widgets/audio/Mica/fondos/acentos/atajos, DevTools/inspección, Memory Saver v3
  (indicador/snapshot/sueño/despertar), descargas nativas (carpeta, duplicados, reservados,
  `MULTIPLE_DOWNLOADS`, progreso, tooltip y layout), smoke de Juegos (#10: página 2048/
  Serpiente y canvas renderizado) y smoke de `EngineBackend`. PR #19 mergeado (`1ce3301`);
  detalle y capturas `*-windows.png` en `docs/BENCHMARK.md`.
- **PoC WebView2 Windows medida (2026-12-21, rama `experiments/webview2-windows` `c8e0f45`,
  sin merge ni promoción)**: `jupiter-webview2-poc` (409 KB, `webview2-com 0.39.1` +
  `windows 0.62.2`, runtime Edge WebView2 159.0.4402.72) con nueva pestaña interna,
  `WebResourceRequested` (403 local sin red), cosméticos por script de inicio, atajos
  F5/Alt+←/→/F12 y CDP opt-in. Nueva pestaña **7 procs / 327 MiB WS / 159 priv / 0,02
  núcleo** vs CEF **5 / 307 / 198 / 0,02**; YouTube 1080p60 AV1 8/979/686/0,21; **4K60 AV1
  8/1103/844/0,42** (1 frame perdido/15 s) vs CEF 7/1289/1147/0,24–0,25; arranque 608 ms vs
  1663 ms; H.264/AAC y AV1/VP9 4K con `powerEfficient=true` (CEF oficial no trae H.264/AAC).
  **Decisión: no promocionar** (falla la puerta de ≥30 % menos RAM/procesos y sube CPU 4K
  ~75 %); queda como laboratorio Windows / posible modo ligero. Detalle en
  `docs/BENCHMARK.md` y `experiments/webview2-windows/REPORT.md` en su rama.
- **Núcleo compartido ampliado (2026-12-21, PR #22 `bf3dc00`)**: `crates/jupiter-core` suma
  `page_theme`, `history`, `bookmarks` y `html` (`data_url`) a `config`/`page_state`;
  `page_start` y `brand(tag)` son parametrizables (tema y marca con escape), y el render de
  historial/marcadores recibe `Config` + etiqueta de motor. `src/{page_theme,history,bookmarks}.rs`
  son fachadas CEF que inyectan la config activa y `Rust · CEF`; `src/state.rs` delega el
  generador `data:`. **82 tests OK** (49 bin + 33 core; antes 77 = 66+11; los 4 de Escudos
  pasan al core), release sin warnings. Siguiente: reutilización en Servo S2b / `EngineBackend`.
- **Escudos en `jupiter-core` (PR #24 `94e59cf`, 2026-12-21)**: `src/shields.rs` y
  `resources/filters.txt` pasan a `crates/jupiter-core/src/shields.rs` y
  `crates/jupiter-core/resources/filters.txt`; `src/main.rs` reexporta `shields` y
  `Cargo.toml`/`Cargo.lock` mueven `adblock`, `base64` y `ureq` al core (el binario conserva
  `base64`/`ureq` para favicons). Sin cambios de API ni comportamiento; `Shields` sigue siendo
  `Send + Sync` y el motor/allowlist/stats/cosméticos/scriptlets/cookies funcionan igual.
- **Juegos en `jupiter-core` (PR #26 `f10a937`, 2026-12-21)**: `src/games.rs` se mueve a
  `crates/jupiter-core/src/games.rs` (`pub mod games;`); `render_page(&Config, brand_tag)` y
  `page_url(&Config, brand_tag)` usan `page_theme::page_start_config`/`brand` y
  `html::data_url` sin CEF ni estado global. `src/games.rs` queda como fachada CEF fina que
  inyecta `current_config()` y `BRAND_TAG`; `browser.rs` no cambia. Se conservan `TITLE`,
  HTML/CSS/JS y los 2 tests existentes, más 1 test puro de tema/marca. **83 tests OK**
  (47 bin + 36 core), release sin warnings. Siguiente: reutilizar el núcleo completo en Servo
  S2b (Paleta ya extraída en PR #28).
- **Paleta en `jupiter-core` (PR #28 `d6e7e73`, 2026-12-21)**: `src/palette.rs` se mueve a
  `crates/jupiter-core/src/palette.rs` (`pub mod palette;`); `render_page(tabs, bookmarks,
  history, search_name, cfg)` usa `page_theme::page_start_config` y conserva la cabecera
  propia `Paleta · Ctrl+K`, y `page_url(tabs, search_engine, cfg)` recolecta marcadores e
  historial reciente deduplicado (máx. 40 de cada uno) y usa `engine_name` + `html::data_url`,
  sin CEF ni estado global. `src/palette.rs` queda como fachada CEF fina que copia pestañas
  y `Config` del estado, suelta el Mutex y llama al núcleo; `browser.rs`/`client.rs` no
  cambian. Se conservan `TITLE`, `ACTION_PREFIX`, `Action`, `TabItem`, `parse_action`, el
  HTML/CSS/JS y los 3 tests existentes, más 1 test puro de tema/cabecera. **84 tests OK**
  (44 bin + 40 core; antes 83 = 47+36), release sin warnings. Siguiente: reutilizar el
  núcleo en Servo S2b.
- **Barra nativa más ostentosa (2026-12-21, PR #52, código `9bfae4c`, rama `feat/chrome-ostentoso-gabriel-windows`)**: `src/icons.rs` añade `orb_pixels` 26×26 con gradiente radial; `src/native_ui.rs` pinta orbe de marca en la barra de pestañas, pestaña activa tipo pill con tinte dinámico del acento (se reconstruye solo al cambiar activo/acento), barra de pestañas 44 px, toolbar 56 px con botones en chips oscuros, campo de dirección más ancho, chips de Escudos/Memory/Descargas en azul profundo, sugerencias con selección tintada, paleta más azulada y caption/borde DWM alineados en `src/win_chrome.rs`. Añadidos `Tab.title_active`/`tab.title_bg` y 2 tests puros (`orb_pixels`, `mix_color`). **90 tests OK** (10 bin + 80 core), release sin warnings, `git diff --check` limpio; captura `docs/capturas/despues-barra-ostentosa-windows.png` y smoke visual en Windows/Victus (ventana real, 5 procesos).
- **Ciclo de vida de pestañas en `EngineBackend` (2026-12-21, PR #53, código `45b622c`, rama `feat/engine-lifecycle-gabriel-windows`)**: el trait neutral suma `attach_view(tab_id, url) -> bool`, `show_view(tab_id) -> bool`, `detach_view(tab_id) -> bool` y `close_all_views() -> usize`; `CefBackend` encapsula crear/adjuntar el `BrowserView` oculto, mostrar una vista y ocultar el resto, quitar la vista/cerrar el navegador al dormir o cerrar pestaña y cerrar todos los navegadores; `browser.rs` delega en el backend y conserva estado de pestañas, historial, Memory Saver y decisión de salir (`quit_message_loop` con conteo 0); `FakeBackend`/`Call` cubren `AttachView`/`ShowView`/`DetachView`/`CloseAllViews` y el test de despacho se amplía. **90 tests OK** (10 bin + 80 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke en vivo Windows/Victus con ventana real (perfil temporal, 5 procesos): arranque, `Ctrl+T` y `Ctrl+W` sin crashes.
- **Ventana/sesión en `EngineBackend` (2026-12-21, PR #54, código `03b434d`, rama `feat/engine-window-gabriel-windows`)**: el trait neutral suma `create_main_window() -> bool` (crea la ventana principal con `MainWindowDelegate`, que construye la UI nativa y restaura/abre la primera pestaña), `set_window_title(title) -> bool` (título de la ventana con el Mutex de `state()` soltado antes de tocar CEF) y `quit()` (salir del bucle de mensajes). `CefBackend` los implementa; `browser.rs` delega en init, activar pestaña, dormir, título y cierre; `client.rs::on_window_destroyed` usa `quit()`; `FakeBackend`/`Call` cubren `CreateMainWindow`/`SetWindowTitle`/`Quit`. La sesión (`save_session`/`restore_session`/`session_snapshot`) sigue siendo lógica del núcleo sobre `config`/estado y usa el ciclo de vida de vistas del backend. **90 tests OK** (10 bin + 80 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke en vivo Windows/Victus con ventana real (perfil temporal): arranque, `Ctrl+T` y `Alt+F4` con 0 procesos restantes.
- **Cargas internas por el backend (2026-12-21, PR #55, código `b931ecc`, rama `feat/engine-frame-nav-gabriel-windows`)**: `src/client.rs::on_before_browse` resuelve el `tab_id` con `tab_id_for_browser` (una sola vez) y las acciones internas de paleta, nueva pestaña, Ajustes y Escudos navegan con `engine::backend().navigate(id, &next)` en vez de `frame.load_url` directo; paleta sigue despachando por `dispatch_palette_action(tab_id, action)`. Sin cambios en la lógica de las páginas ni en `EngineBackend` (reutiliza `navigate`). **90 tests OK** (10 bin + 80 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke en vivo Windows/Victus con ventana real: URL interna de Escudos desde la barra carga `Escudos - Jupiter Rust` y `Alt+F4` deja 0 procesos.
- **Rendimiento de nueva pestaña y `data:` (2026-12-21, PR #56, código `b08c29c`, rama `perf/newtab-url-cache-gabriel-windows`)**: `AppState` gana `newtab_url: Option<(String, String)>` con clave pura `newtab_cache_key` (`search_engine|page_theme|accent`) para que `state::new_tab_url()` no regenere ni percent-codifique el HTML en cada pestaña; se recalcula sola al cambiar config. `crates/jupiter-core/src/html.rs::data_url` usa tabla hexadecimal y reserva 3× (sin `format!` por byte); `client.rs` usa `new_tab_url()` al cerrar acciones de inicio; `newtab::page_url` sin uso se sustituye por `page_url_for(&Config)`. Microbench Windows/Victus: HTML de inicio 30 348 B, render 0,013 ms, `data_url` **0,907 ms → 0,061 ms** (~15×). Arranque en ventana real con `LOCALAPPDATA` temporal nuevo (3 reps, mismo build máquina): mediana 1408 → 635 ms (condicionado por caché de disco/OS; la mejora atribuible directa es el microbench + caché). Reposo 10 s: 5 procs / 312 MiB WS / 203 priv / 0,22 % total (0,03 núcleo) vs base 5/316/201/0,33 %. **91 tests OK** (11 bin + 80 core; +1 test puro `newtab_cache_key`), release sin warnings, `git diff --check` limpio.
- **Clima opcional en el inicio (2026-12-21, PR #57, código `dd3731f`, rama `feat/clima-opcional-inicio-gabriel-windows`)**: `Config` suma `weather_enabled` (false por defecto) y `weather_place` (`clean_place` puro: sin controles, espacios colapsados, máx. 64; parse/format/clean con tests); Ajustes añade tarjeta **Clima** con toggle y formulario GET de ciudad (valor escapado); `newtab.rs` añade widget `Clima` (temperatura, estado WMO, máx/mín, ciudad) solo si `weather_enabled`, con `WEATHER_SCRIPT` separado (geocoding + forecast de Open-Meteo vía `fetch`, estados de carga/error/sin conexión/sin ciudad); desactivado no incluye widget ni URLs de red; la clave de caché de `new_tab_url` incluye ambos campos; tests nuevos en config/settings/newtab/clave. **94 tests OK** (11 bin + 83 core; +3), release sin warnings, `git diff --check` limpio; smoke real Windows/Victus con perfil temporal: activar clima + ciudad Madrid en Ajustes, nueva pestaña muestra **7° · Parcialmente nublado · máx 8° · mín 5° · Madrid · España**; captura `docs/capturas/despues-clima-inicio-windows.png`.
- **Icono, manifest SegmentHeap y modo GUI en Windows (2026-12-21, PR #58, código `3776a31`, rama `feat/build-windows-icono-segmentheap-gabriel-windows`)**: `build.rs` usa `winresource 0.1.34` (build-dependency solo Windows) para incrustar `assets/icon.ico` (planeta 3D con bandas y anillo diseñado en `assets/icon.sculta` con Sculta → `assets/icon-source.png` → `scripts/make-icon.ps1`), `ProductName`/`FileDescription` = `Jupiter Rust` y manifest con `SegmentHeap` (aplica también a los procesos hijo de CEF); `src/main.rs` añade `windows_subsystem = "windows"` en release. Verificado PE subsystem=2 GUI y metadatos; medición con nueva pestaña + 3 webs de fondo (2 reps): WS 698/714 → **682/679 MiB** y privada 429/460 → **415/416 MiB** (8 procs igual, CPU similar; −3,6 % WS, −6,5 % privada de media, con salvedad de contenido web variable). **94 tests OK** (11 bin + 83 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; análisis de ytm-rs (Aeri, GPL-3.0) y Sculta (GPL-3.0) en `docs/REFERENCIA-YTM-RS.md`.
- **Logo visible en ventana y barra (2026-12-21, PR #59, código `2791349`, rama `feat/logo-visible-gabriel-windows`)**: `scripts/make-icon.ps1` escribe además `assets/icon-32.rgba` y `icon-64.rgba`; `src/icons.rs` los incrusta (`LOGO_32`/`LOGO_64`) y añade `premultiply_rgba` puro (sustituye al orbe 2D procedural); `native_ui.rs` pinta el logo 3D en el botón de nueva pestaña (32×32) y lo aplica como icono de ventana con `Window::set_window_icon` (32/64 px); `win_chrome.rs` añade `WM_SETICON` con `ExtractIconExW` del propio exe (titlebar/alt-tab/taskbar) en vez del icono genérico azul de CEF Views. **94 tests OK** (11 bin + 83 core; test de logo reemplaza al del orbe), release sin warnings, `git diff --check` limpio; verificado con captura real Windows/Victus: logo en barra de título, barra de pestañas y taskbar.
- **Perfil aislado y modo portable (2026-12-21, PR #60, código `4de0b9c`, rama `feat/perfil-portable-gabriel-windows`)**: `config::data_dir()` se resuelve una vez por proceso y usa `<exe>/data` si hay `portable.txt` junto al ejecutable (`resolve_data_dir` puro con test, fallback Windows `%LOCALAPPDATA%\JupiterRust` / Linux XDG/HOME / temp); `main.rs` fija `Settings.cache_path = <datos>/cef/cache`, `root_cache_path = <datos>/cef` y `persist_session_cookies=1`, separando cookies/caché del `CEF\User Data` global. **95 tests OK** (11 bin + 84 core; +1), release sin warnings, `git diff --check` limpio; smoke real Windows/Victus: perfil normal bajo `JupiterRust\cef` con `--user-data-dir` temporal verificado; copia portable con `data\config.txt` + `data\cef` y nada en `LOCALAPPDATA`; cierre 0 procesos. Nota: dos instancias simultáneas con el mismo `root_cache_path` no están soportadas aún (pendiente instancia única/deep links).
- **Instancia única y URLs por línea de comandos (2026-12-21, PR #61, código `b0565a9`, rama `feat/instancia-unica-urls-gabriel-windows`)**: `src/single_instance.rs` con pipe por perfil (`\\.\pipe\jupiter-rs-<fnv1a de data_dir>`, portable e instalado conviven); `main` recoge URLs de `argv` (ignora flags) y si hay instancia en marcha le envía las líneas + `__SHOW__` por el pipe y sale antes de inicializar CEF; la instancia viva escucha en un hilo (`CreateNamedPipeW`/`ConnectNamedPipe`/`ReadFile` con `ERROR_PIPE_CONNECTED`), encola en `PENDING` y postea `FlushPending` al hilo UI; `flush_pending` (también llamado en `on_window_created`) abre las URLs con `normalize_input`/`open_tab` y llama a `focus_window()` (`show`+`activate`); test de helpers (`pipe_name_for_dir` normalizado, `parse_payload`, `url_args`); en no-Windows el forwarding es no-op y las URLs de `argv` se abren igual. **96 tests OK** (12 bin + 84 core; +1), release sin warnings, `git diff --check` limpio; smoke real Windows/Victus con copia portable: 1.ª instancia 6 procs/1 ventana; 2.ª con `https://jupiter.invalid/shields?site=example.com` sale y la 1.ª abre `Escudos - Jupiter Rust`; 3.ª sin args sale y trae la ventana al frente; cierre 0 procesos.
- **Ventana redimensionable, maximizable y minimizable (2026-12-21, PR #62, código `0af8d90`, rama `fix/ventana-redimensionable-gabriel-windows`)**: `MainWindowDelegate` (client.rs) implementa `can_resize`, `can_maximize` y `can_minimize` devolviendo 1 (cef-rs los deja en `Default::default()` = 0, por lo que la ventana nacía sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/`WS_MAXIMIZEBOX`). Verificado en vivo Windows/Victus: estilo `0x16CF0000` con los tres bits activos, `ShowWindow` minimizar/maximizar/restaurar OK y botones — □ ✕ visibles en la barra de título (`docs/capturas/despues-ventana-botones-windows.png`); fallo cef-rs #21 documentado en README. **96 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio.
- **Tema personalizado con `theme.conf` (2026-12-21, PR #63, código `7465a42`, rama `feat/theme-conf-gabriel-windows`)**: `crates/jupiter-core/src/page_theme.rs` añade `ThemeOverride`, `parse_theme_override` (`accent`, `accent_2`, `accent_text`, `bg` en `#RRGGBB`), `theme_css_for(&Config)` (tokens efectivos), `ui_accent(&Config)` (color de la barra nativa) y deriva `accent_2`/`accent_text` si solo se da `accent`; `config::load` lee `theme.conf` de la carpeta de datos (no se guarda en `config.txt`); `page_start_config` usa `theme_css_for`; `native_ui` usa `ui_accent` en pestaña activa, sugerencias, estrella de marcador y Escudos; Ajustes muestra nota "Tema personalizado" si hay override. Tests nuevos de parseo/derivación/aplicación y nota. **98 tests OK** (12 bin + 86 core; +2), release sin warnings, `git diff --check` limpio; smoke visual Windows/Victus con `theme.conf` (`accent=#ff7a1a`, `bg=#140d0a`): barra e inicio con acento naranja cálido y fondo cálido.
- **Clic en pestaña/× ya no cierra el navegador y título de ventana fijo (2026-12-21, PR #64, código `08809cb`, rama `fix/click-pestana-cierra-navegador-gabriel-windows`)**: `ActionButton::on_button_pressed` ya no ejecuta `on_action` dentro del callback del botón: encola `DeferredAction` con `post_task(ThreadId::UI, ...)` para el siguiente ciclo del hilo UI. Así activar/cerrar pestaña puede reconstruir o eliminar los botones de la barra (incluido el pulsado) sin destruir un `LabelButton` de CEF Views a mitad de su evento de clic (fallo CEF Views #22 en README; antes el proceso moría con crashpad al pulsar la × o el título de una pestaña). Además el título de la ventana es fijo `Jupiter Rust`: se elimina `window_title_for` y `update_tab_title` ya no toca la ventana; `on_window_created` fija el título una vez (se acabó el «Nueva pestaña» repetido arriba y en la pestaña). **98 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke con pulsos directos al HWND: título `Jupiter Rust` estable y el proceso sobrevive a clics en títulos/X de pestaña (2 pestañas y última pestaña).
- **Barra de título sin texto (2026-12-21, PR #65, rama `fix/barra-titulo-sin-texto-gabriel-windows`)**: `client.rs::on_window_created` fija `set_window_title("")`; la barra de título de Windows queda solo con el logo a la izquierda y — □ ✕ a la derecha (sin «Jupiter Rust» ni el título de la pestaña repetido; taskbar/alt-tab siguen usando el icono y `ProductName` del exe). **98 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio; smoke visual con captura (barra sin texto).
- **Cobertura funcional y palancas de optimización (2026-12-21)**: actualizado `docs/MAPA.md` con la cobertura funcional, los pendientes (updater/instalador, Doom, socket Unix, decisión H.264/AAC, presets/i18n/CI) y la tabla de palancas para lo que no está en Rust (CEF/Chromium, CEF Views, códecs H.264/AAC, extensiones, Gecko, contenido web, drivers): qué controla el shell Rust, qué se ha aplicado ya (flags, Memory Saver, perfil portable, SegmentHeap, `data_url` cache, iconos/logo, DWM, acciones diferidas) y próximos pasos medibles. Sin cambios de código; docs only.
- **Reabrir pestaña cerrada con Ctrl+Mayús+T (2026-12-21, PR #67, código `aeaa61f`, rama `feat/reabrir-pestana-cerrada-gabriel-windows`)**: `Command::ReopenClosedTab` en `crates/jupiter-core/src/shortcuts.rs` (+ test); `AppState::closed_tabs: Vec<ClosedTab>` con `ClosedTab { url, keep_awake }`, `MAX_CLOSED_TABS = 16` y `push_closed_tab` puro (ignora vacías/`about:blank`, recorta a 16) + test; `close_tab` apila la pestaña web cerrada antes de quitarla y `browser::reopen_closed_tab()` saca la última y la reabre activa con su `keep_awake`; `src/shortcuts.rs` despacha la orden. **100 tests OK** (13 bin + 87 core; +2), release sin warnings, `git diff --check` limpio; smoke de arranque con el binario final.
- **Empaquetado portable e instalador Windows (2026-12-21, PR #68, rama `feat/empaquetado-portable-instalador-gabriel-windows`)**: `scripts/package-windows.ps1` copia el runtime CEF (lista blanca: exe, `libcef.dll`, `chrome_elf.dll`, paks, d3dcompiler/dxcompiler, `icudtl.dat`, `v8_context_snapshot.bin`, swiftshader/vulkan, `locales/`, `CREDITS.html`) + README + `icon.ico` a `dist\payload` y `dist\JupiterRust-<versión>-portable` (con `portable.txt`) y comprime `dist\JupiterRust-<versión>-portable.zip` (**188,2 MB comprimido / 428,5 MB descomprimido**); con `-Installer` busca `ISCC.exe` y compila `installer/jupiter-rs.iss` (Inno Setup 6 por usuario, LZMA2, accesos directos, desinstalador); `/dist` en `.gitignore`. **100 tests OK** (sin cambio de conteo), release sin warnings, `git diff --check` limpio; portable validado extrayendo el zip en carpeta temporal: arranca con `data\config.txt` y `data\cef` junto al exe, nada en `LOCALAPPDATA`, cierre 0 procesos; en esta PC no hay ISCC (el script avisa y deja el portable; el `.iss` queda listo para compilar al instalar Inno Setup 6).
- **Página de Actualizaciones (2026-12-21, PR #69, rama `feat/actualizaciones-github-gabriel-windows`)**: `crates/jupiter-core/src/update.rs` (`TITLE`, `OPEN_URL`, `RELEASES_API`, `RELEASES_PAGE`, `render_page(current_version, &Config, brand_tag)` y `page_url`; HTML/JS autocontenido que consulta `api.github.com/repos/gabrielmolletones19-star/jupiter-rs/releases/latest` al abrirse o al pulsar el botón, compara semver con pre-releases, muestra notas/tamaño/SHA-256 y enlace de descarga del instalador o portable; solo acepta URLs `https://github.com/` y `https://api.github.com/`; estados «al día», 404 sin releases, error de red y etiqueta inválida) + tests de render/escape/constantes. Fachada `src/update.rs` (`handle_action` para `https://jupiter.invalid/update`, `page_url` con `env!("CARGO_PKG_VERSION")`, tema y marca activos), intercepción en `client.rs::on_before_browse`, enlace en el pie de Ajustes (`settings.rs` + test), `Action::Updates`/`"updates"` en la paleta con icono y comando propios (+tests) y despacho en `browser.rs`. `build.rs`: manifest Windows con `PerMonitorV2` explícito. **103 tests OK** (13 bin + 90 core; +3), release sin warnings, `git diff --check` limpio; smoke con CDP sobre el binario final: fetch real a GitHub → «Todavía no hay releases publicadas», mock de release v0.2.0 → «Nueva versión disponible: Jupiter Rust 0.2.0» + `Descargar JupiterRust-setup-0.2.0.exe (187,9 MB)` + SHA-256; captura `docs/capturas/despues-actualizaciones-windows.png` (el script de captura debe fijar PerMonitorV2 antes de `PrintWindow` para no recortar a 125 %).
- **Medición honesta «navegador para usuario promedio» (2026-12-21, docs)**: `docs/MAPA.md` §2.3 pondera 9 bloques (navegación 20 %, multimedia/compatibilidad 20 %, privacidad 10 %, ajustes 8 %, descargas 5 %, datos personales/migración 15 %, distribución/actualización 10 %, extensiones/ecosistema 5 %, UX/accesibilidad 7 %). Resultado **~65 % (rango 62–68 %)**: navegador diario válido para usuario técnico/aventurero, aún no sin peros para usuario promedio; concentra el ~35 % restante en H.264/AAC + DRM (bloque 2), importar datos/contraseñas/perfiles (bloque 6) y compilar/probar instalador + release + updater nativo + firma (bloque 7). Incluye tabla de cuánto sube cada paso (A–E) hasta ~90 % y prioridad recomendada A → B → C/D → E. Docs only.
- **Importar marcadores HTML de Chrome/Edge/Firefox (2026-12-21, PR #71, rama `feat/importar-marcadores-html-gabriel-windows`)**: `crates/jupiter-core/src/bookmarks.rs` añade `IMPORT_URL` (`https://jupiter.invalid/bookmarks/import`) e `is_import_action`; `attr_value`, `decode_html_entities` (comunes, acentuadas y numéricas/hex), `strip_tags`, `parse_netscape_html` (formato Netscape/Chromium: comillas simples/dobles/sin comillas, mayúsculas/minúsculas, solo http/https, sin duplicados, tope 1000), `merge_imported` puro, `import_html`/`import_file` (máximo 8 MB) y render con botón «Importar HTML» y aviso (`render_page_with_notice`/`page_url_with_notice`); 4 tests nuevos (parseo Chrome/Edge/Firefox con entidades y duplicados, fusión/tope, acción y render/escape). Fachada `src/bookmarks.rs`: `prompt_import` con `BrowserHost::run_file_dialog` y `BookmarkImportDialog` (`wrap_run_file_dialog_callback!`; al elegir archivo importa y navega a la página con aviso); intercepción en `client.rs::on_before_browse`. **107 tests OK** (13 bin + 94 core; +4), release sin warnings, `git diff --check` limpio; smoke CDP: página de Marcadores con botón, diálogo nativo «Importar marcadores HTML (Chrome, Edge, Firefox)» abierto y cerrado con `WM_CLOSE` sin tumbar la app (el callback se invocó con lista vacía, como cancelar); captura `docs/capturas/despues-marcadores-importar-windows.png`. Automatizar la selección de archivo en el diálogo moderno de Windows por mensajes al HWND no funcionó (no es fallo de la app).
- **Bóveda local de contraseñas cifrada + importar CSV (2026-12-21, PR #72, rama `feat/gestor-contrasenas-local-gabriel-windows`)**: `crates/jupiter-core/src/passwords.rs` (`ACTION_BASE`, `ACTION_PREFIX`, `IMPORT_URL`, `VaultStatus`, `Credential`; cripto con `ring`: PBKDF2-HMAC-SHA256 210 000 iteraciones + AES-256-GCM, `vault.bin` = `JUPV1` + iteraciones + salt 16 B + nonce 12 B + cifrado; clave solo en memoria y se borra al bloquear; `create`/`unlock`/`lock`/`entries`/`add`/`remove`/`import_csv_text`/`import_csv_file`, `serialize_credentials`/`parse_credentials`, `normalize_site`, `parse_csv_rows`/`parse_csv` RFC 4180 (Chrome/Edge/Firefox), `merge_credentials`, `apply_action` de `?create/unlock/lock/add/del`, `render_page`/`page_url`/`page_url_with_notice`, `is_import_action`; 8 tests nuevos). `ring = "0.17"` como dependencia directa de `jupiter-core` (ya estaba por `rustls`; `Cargo.lock` +1 línea). Fachada `src/passwords.rs` (`handle_action`, `page_url`, `PasswordImportDialog` + `prompt_import` con `BrowserHost::run_file_dialog` para `.csv`), intercepción en `client.rs::on_before_browse` (acción y diálogo), `Action::Passwords`/`"passwords"` en la paleta con icono de llave y comando (+tests), enlace **Contraseñas** en el pie de Ajustes y `mod passwords`. **115 tests OK** (13 bin + 102 core; +8), release sin warnings, `git diff --check` limpio; smoke CDP real con perfil temporal: crear bóveda (master `MaestraSegura123`), añadir `https://www.Example.com/login` → `example.com` con contraseña `s3cr3t!<&`, bloquear, master incorrecta → error, desbloquear y persistencia tras reiniciar; `vault.bin` 125 B con `JUPV1` sin texto plano; diálogo «Importar contraseñas CSV (Chrome, Edge, Firefox)» abierto y cerrado con `WM_CLOSE`; captura `docs/capturas/despues-contrasenas-windows.png`. Pendiente: autollenado/guardar al iniciar sesión y perfiles con UI.
- **Perfiles múltiples con UI (2026-12-21, PR #73, rama `feat/perfiles-multiples-gabriel-windows`)**: `crates/jupiter-core/src/profiles.rs` (`TITLE`, `ACTION_BASE`, `ACTION_PREFIX`, `Profile`, `ProfileSet`, `valid_id`, `parse_profiles`/`format_profiles`/`load_from`/`save_to`, `profile_dir`/`data_dir_for`, `slugify`, `create_profile`/`rename_profile`/`remove_profile`/`set_active_profile`, `apply_query` con `QueryOutcome`, `apply_action` real sobre la base, `render_page`/`page_url`/`page_url_with_notice`; 6 tests nuevos). `profiles.txt` en la carpeta base (`active=<id>` + `id\tNombre`); `default` («Principal») usa la carpeta base y el resto `<base>/profiles/<id>`, cada uno con su config/sesión/historial/marcadores/contraseñas/CEF; eliminar no permite Principal ni activo y borra la carpeta; cambiar guarda `active`, lanza nueva instancia y cierra la ventana actual. `config::base_data_dir()` nuevo y `data_dir()` resuelve el perfil activo (`DATA_DIR` OnceLock). `html::percent_decode`/`parse_query` compartidos con contraseñas (+test). Fachada `src/profiles.rs` (`handle_action`, `page_url`, `page_url_with_notice`, `CloseWindowTask` con `post_task(ThreadId::UI)` para cerrar la ventana fuera del callback), intercepción en `client.rs::on_before_browse`, `Action::Profiles`/`"profiles"` en la paleta con icono de usuarios y comando (+tests), enlace **Perfiles** en el pie de Ajustes (+test), `mod profiles` y `pub mod profiles`. `scripts/shot-window.ps1` elige la ventana visible más grande del proceso (EnumWindows) en vez de `MainWindowHandle`. **121 tests OK** (13 bin + 108 core; +6), release sin warnings, `git diff --check` limpio; smoke CDP real con perfil temporal: crear «Trabajo» → `profiles.txt`; cambiar → proceso nuevo (pid distinto) con `profiles\trabajo\{config.txt,session.txt,lists-v2.txt,cef}` y base intacta; volver a Principal → proceso nuevo y `profiles/trabajo` conserva sus datos; renombrar a «Trabajo 2026» y eliminar → carpeta borrada y `profiles.txt` solo con Principal; captura `docs/capturas/despues-perfiles-windows.png`. Nota: en el smoke el proceso relanzado hereda `JUPITER_CDP_PORT` y puede no reabrir CDP si el puerto aún estaba ocupado; no afecta al uso normal. Pendiente del bloque 6: autollenado/guardar contraseñas al iniciar sesión en webs e importar historial/sync.
- **Autollenado y guardado de contraseñas en webs (2026-12-21, PR #74, rama `feat/autollenado-contrasenas-gabriel-windows`)**: `crates/jupiter-core/src/passwords.rs` añade `PASSWORD_SAVE_PREFIX`, `site_matches` (host igual o subdominio de lo guardado, nunca `evil-example.com`), `filter_credentials_for_url`/`credentials_for_url`, `save_from_login` (solo con bóveda desbloqueada; actualiza la credencial existente del host/subdominio con el mismo usuario o crea una nueva; devuelve si hubo cambio), `js_string` (escape ASCII seguro), `build_login_helper_script` (rellena usuario/contraseña con `input`/`change`, detecta usuario previo o hidden, escucha `submit` en captura y avisa por consola `__JUPITER_PW_SAVE__<u>|<p>` urlencoded) y `login_helper_script` (`None` si bóveda bloqueada o URL no web); 2 tests nuevos (filtrado host/subdominio y escape/opt-in). `EngineBackend::inject_password_helper` (+ `FakeBackend::InjectPasswordHelper`) se llama en `on_load_end` (frame principal) y ejecuta el script con `frame.execute_java_script`; `ConsoleSignal::PasswordSave` + `EngineEvent::PasswordSave` en `engine.rs`/`client.rs` (+test de clasificación) llevan el login a `save_from_login`. **123 tests OK** (13 bin + 110 core; +2), release sin warnings, `git diff --check` limpio; smoke real con servidor HTTP local (`127.0.0.1:8123`) y CDP: bóveda desbloqueada con `127.0.0.1` / `ana@example.com` / `claveVieja` → `/login` con ambos campos autollenados → cambiar contraseña a `claveNueva&<` y enviar → volver a Contraseñas y ver 1 sola entrada actualizada (sin duplicar). Bug corregido en el script: `compareDocumentPosition(pw) & 4` (FOLLOWING) para detectar el input de usuario previo. Pendiente: importar historial/sync.
- **Aplicador nativo de actualizaciones + script de release (2026-12-21, PR #75, rama `feat/aplicador-actualizaciones-gabriel-windows`)**: `crates/jupiter-core/src/update.rs` añade `INSTALL_URL` (`https://jupiter.invalid/update/install`), `ReleaseAsset`/`ReleaseInfo`, `parse_release` (con `serde_json` como dependencia directa nueva de `jupiter-core`; ya estaba en el árbol, `Cargo.lock` +1 línea), `is_newer_version` (semver + pre-releases), `is_trusted_asset_url`/`preferred_asset` (instalador `.exe` > `-portable.zip` > `.exe` > `.zip`; solo `https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/...`; con `JUPITER_UPDATE_API` en dev acepta loopback), `safe_asset_name`, `sha256_hex`/`verify_digest` (con `ring`), `download_asset_to` (streaming con límite 400 MB), `download_latest` (consulta API, comprueba versión nueva, descarga en `<datos>/updates/`, verifica `digest` `sha256:` de GitHub y borra el archivo si no coincide), `parse_update_args` (`--apply-update <ruta> [--after=<pid>]`), `render_progress_page`/`render_result_page` y `is_install_action`; JS de la página con botón **Instalar automáticamente**; 5 tests nuevos (parseo release/semver, selección/URL segura, vectors SHA-256, args del helper, páginas). `src/update.rs`: `start_install` con hilo + `UpdateFinishedTask`/`CloseAfterUpdateTask` (`post_task(ThreadId::UI)`), `launch_apply_helper`, y `apply_update_helper` invocado en `main.rs` antes de `api_hash`/CEF (espera al pid con Win32 `OpenProcess`/`WaitForSingleObject` o `/proc` en Unix; ejecuta `.exe` con `/SILENT /NORESTART`, `.cmd`/`.bat` vía `cmd /C`, `.ps1` con PowerShell, `.sh` con `sh`; registra `updates/apply.log`); intercepción de `update/install` en `client.rs::on_before_browse`. `scripts/release-windows.ps1` (empaqueta con `package-windows.ps1 -SkipBuild -Installer`, valida Tag/versión, `gh release create` con portable + setup si existe, `-Draft`/`-Prerelease`/`-DryRun`; probado `-DryRun`). **128 tests OK** (13 bin + 115 core; +5), release sin warnings, `git diff --check` limpio; smoke con servidor HTTP local (`JUPITER_UPDATE_API=http://127.0.0.1:8124/api/good`): release `v9.9.9` con `JupiterRust-setup-9.9.9.cmd` y digest SHA-256 válido → descarga en `JupiterRust\updates\` con hash coincidente, la app cierra tras lanzar el helper y el helper ejecuta el `.cmd` tras esperar al pid (marcador «instalado por updater», `apply.log` «lanzado»); con `/api/bad` (digest incorrecto) → página «el SHA-256 del archivo descargado no coincide con el publicado; descarga cancelada», sin archivo en disco y app viva. Pendiente: instalar Inno Setup 6 y compilar/probar el instalador, firmar el código y publicar la primera release real con `scripts\release-windows.ps1`.
- **Instalador Inno Setup compilado/probado + release v0.1.0 publicada + análisis Madify (2026-12-22, PR #77, rama `feat/instalador-release-v0.1.0-gabriel-windows`)**: **Inno Setup 6.7.3** instalado con winget (`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`); `scripts\package-windows.ps1 -SkipBuild -Installer` generó `dist\JupiterRust-setup-0.1.0.exe` (143 879 582 B, compilación 152,4 s, LZMA2/ultra) y `dist\JupiterRust-0.1.0-portable.zip` (197 743 476 B). Instalador probado en `%TEMP%\opencode\install-test` con `/VERYSILENT /NOICONS /DIR=…`: exit 0, 238 archivos / 433,6 MB (`jupiter-rs.exe`, `libcef.dll`, `locales/`, `unins000.exe`), el exe instalado arranca (6 procesos, ventana viva) con `LOCALAPPDATA` temporal y crea `config.txt`; desinstalador silencioso exit 0 y borra la carpeta. **Release v0.1.0 publicada** con `scripts\release-windows.ps1 -Tag v0.1.0 -NotesFile … -SkipPackage`: https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.1.0 (no draft, no prerelease) con `JupiterRust-0.1.0-portable.zip` (digest `sha256:a03a8907609ae1ef01b6887850809aa61a237bc4834cc112aff639e4108341be`) y `JupiterRust-setup-0.1.0.exe` (digest `sha256:bad94eafdf28076c4f959687e0a4204627c50e4832c7f5fec259551e85c817d1`), ambos iguales a `Get-FileHash` local. Smoke real con GitHub (sin `JUPITER_UPDATE_API`): la página Actualizaciones muestra «Estás al día · Tienes la versión 0.1.0 y la última publicada es v0.1.0» y el aplicador nativo responde «ya tienes la última versión (0.1.0)». **Madify** anotado en `docs/PLAN-EJECUCION.md` (carril 6) y `docs/REFERENCIA-YTM-RS.md`: repo principal sin código, fuente MIT en `madriztra/Madify-Source`, UI Rust (Win32+GDI+) con **WebView2** del sistema (misma stack de la PoC `experiments/webview2-windows`, Windows-only); no se prueba como backend, se anotan ideas (CRX3/extensions, reader mode, pestañas verticales, DoH). **135 tests OK** (13 bin + 122 core; sin cambios de código Rust), release sin warnings, `git diff --check` limpio. Falta solo firma de código (certificado) para SmartScreen.
- **Importar historial de Chrome/Edge/Brave/Firefox (2026-12-22, PR #78, rama `feat/importar-historial-gabriel-windows`)**: `crates/jupiter-core/src/history_import.rs` nuevo (`IMPORT_URL`, `Browser{Chrome,Edge,Brave,Firefox}`, `unix_from_chromium_time`/`unix_from_firefox_time`, `search_roots`/`find_history_file_in`/`find_history_file`, lectura `rusqlite` en solo lectura o copia temporal con `-wal` (`open_readable`/`with_db`), `read_chromium_history` (`urls`), `read_firefox_history` (`moz_places`), `read_any_history` por tablas, `import_from_path`/`import_from_browser`, `is_import_action`/`is_file_import`/`browser_from_url`; 5 tests con DBs SQLite en temp y 1 de rutas/timestamps… total 7 tests nuevos con `history.rs`). `history.rs`: `merge_history` puro (por URL la visita más reciente y su título, orden ascendente, tope 500), `import_entries`, `OPEN_URL`/`is_page_action`, `render_page_with_notice`/`page_url_with_notice` con panel desplegable «Importar historial de otro navegador» (Chrome, Edge, Brave, Firefox, «Elegir archivo…») y aviso escapado. `rusqlite 0.44` con `libsqlite3-sys 0.41` bundled como dependencia directa de `jupiter-core` (`Cargo.lock` +82 líneas; exe release 9,19 → 10,98 MB). Fachada `src/history.rs` (`handle_action`, `import_notice_from_url`, `prompt_import` con `HistoryImportDialog` y filtros `History;places.sqlite;*.sqlite;*.db`), intercepción en `client.rs::on_before_browse` (acción por navegador, diálogo de archivo y página `https://jupiter.invalid/history` en la cadena `internal`). **142 tests OK** (13 bin + 129 core; +7), release sin warnings, `git diff --check` limpio; smoke real con `LOCALAPPDATA`/`APPDATA` temporales y DBs de prueba creadas con `node:sqlite`: Chrome → «2 visitas nuevas importadas · 0 ya estaban» (filtra `chrome://settings`), Firefox → «1 visitas nuevas · 1 ya estaban» (`about:blank` filtrada), Edge sin base → «No se pudo importar: no se encontró el historial de Edge en este equipo.»; `history.txt` con las 3 visitas y timestamps Unix correctos; «Elegir archivo…» abre el diálogo nativo «Importar historial (History de Chrome/Edge/Brave o places.sqlite de Firefox)» y `WM_CLOSE` lo cierra dejando la app viva; captura `docs/capturas/despues-historial-importar-windows.png`.
- **Doom offline (raycaster propio) (2026-12-22, PR #79, rama `feat/doom-offline-gabriel-windows`)**: `crates/jupiter-core/src/games.rs` añade tercer juego **Doom** en la página Juegos: motor raycasting propio en JS/canvas (`DOOM_MAP` 16×16 validado por BFS: 163 celdas libres todas alcanzables), jugador en (1.5,1.5) y 5 demonios, HUD (`doom-health`/`doom-ammo`/`doom-score`), botones `doom-toggle`/`doom-reset`, estado `status-doom`, sprites billboard con `doomSpriteCanvas` y z-buffer por columna, minimapa, mira, overlays de disparo/daño/victoria/derrota, IA de persecución/ataque con línea de visión (`doomLineClear`), disparo con cono (`dot >= 0.985`), cooldown 0.32 s y alcance 10, pausa/reanudación (`doomResume`/`doomStopLoop`/`doomToggle`), teclado W/A/S/D + flechas + Espacio y clic en canvas, bucle `setTimeout(16)` con `performance.now()` que se detiene al salir del juego o con `document.hidden`; hooks `__jupiterDoom` (`state` con x/y/angle/health/ammo/score/running/paused/over/won/frame/starts/keys/enemiesAlive, `shoot`, `toggle`, `reset`, `key`) y `__jupiterGames.show`. CSS `#doom-canvas`; subtítulo de Juegos y descripción de la paleta actualizados a «2048, Serpiente y Doom». Test de render ampliado (sin cambio de conteo). **142 tests OK** (13 bin + 129 core), release sin warnings, `git diff --check` limpio; JS validado con `node` (`new Function`); smoke real CDP con perfil temporal (esperas dentro de la página con `setTimeout` del renderer; nota: en ventana CEF ocluida el reloj del renderer se acelera ~11×, por eso se usa el reloj de página): `W` 500 ms → x 1.5→2.84 sin daño; 2 disparos con 400 ms → score 100, munición 38, 4 demonios vivos, vida 100; pausa congela `frame` y reanudar vuelve a `running=true`; captura `docs/capturas/despues-juegos-doom-windows.png`.
- **Privacidad/borrar datos + abrir descargas y PDF externo (2026-12-22, PR #80, rama `feat/privacidad-borrar-datos-gabriel-windows`)**: `crates/jupiter-core/src/privacy.rs` nuevo (`TITLE`, `OPEN_URL` `https://jupiter.invalid/privacy`, `CLEAR_URL` `https://jupiter.invalid/privacy/clear`, `ClearKind{History,Downloads,Cache,Cookies,All}` con `id`/`from_id`, `clear_kind_from_url`, `is_page_action`, `PrivacyStats{history,downloads,cache_pending}`, `current_stats`, `render_page` con contadores, botones y aviso escapado, `page_url`, `CACHE_CLEAR_FLAG`/`cache_flag_path_in`/`mark_cache_clear_in`/`mark_cache_clear`/`apply_startup_cleanup_in`/`apply_startup_cleanup`; 4 tests nuevos). Fachada `src/privacy.rs`: `wrap_delete_cookies_callback!` + `wrap_completion_callback!`, borra historial con `history::clear()` (nuevo en `crates/jupiter-core/src/history.rs`), cookies con `cookie_manager_get_global_manager(None)` + `delete_cookies("", "")`, caché con `request_context_get_global_context().clear_http_cache(...)` + `mark_cache_clear()`, lista de descargas con `downloads::clear_records()` (nuevo), avisos en español y navegación a la página con aviso; `main.rs` llama `jupiter_core::privacy::apply_startup_cleanup_in(&data_dir)` antes de crear/abrir `cef/cache` y `CefInitialize`. `crates/jupiter-core/src/downloads.rs`: `OPEN_URL`, `ACTION_PREFIX` (`https://jupiter.invalid/downloads/`), `DownloadAction{Open(id),OpenFolder(id),OpenDir,Clear}`, `parse_action`, `is_page_action`, `clear_records`, `completed_path`, `is_pdf_path`, `open_with_system` (`ShellExecuteW("open")` / `xdg-open` / `open`), `render_page_with_notice`/`page_url_with_notice` con botones «Abrir»/«Abrir PDF» (según extensión) y «Abrir carpeta» para completadas, «Abrir carpeta»/«Vaciar lista» y aviso (3 tests nuevos); fachada `src/downloads.rs` (`is_action`, `is_open_url`, `handle_action` con avisos de archivo inexistente/PDF/app del sistema/lista vaciada) y `client.rs` intercepta `/downloads`, `/downloads/...`, `/privacy` y `/privacy/clear?...`. Ajustes suma tarjeta **Privacidad** con botón «Abrir Privacidad» y enlace en el pie; paleta suma `Action::Privacy` (`privacy`) con icono de papelera y comando (+test); `browser.rs` despacha la acción. **149 tests OK** (13 bin + 136 core; +7), release sin warnings, `git diff --check` limpio; smoke CDP real con `LOCALAPPDATA`/`APPDATA`/`USERPROFILE` temporales, `history.txt` con 2 visitas y `cef/cache/blob.bin`, y servidor HTTP local `127.0.0.1:9457`: Privacidad muestra «2 visitas guardadas»; borrar historial → aviso «Historial borrado (4 visitas).», estado vacío y `history.txt` eliminado; cookie `jup=1` → borrar cookies → aviso «Cookies borradas.» y `document.cookie` vacío al volver; descarga `informe-doom.pdf` (85 B) → página Descargas con «COMPLETADA», «Abrir PDF» (`/downloads/open?id=1`), «Abrir carpeta», «Vaciar lista»; borrar el archivo y pulsar `open?id=1` → aviso «El archivo ya no existe en disco: …» (sin lanzar app externa); «Vaciar lista» → «Lista vaciada: 1 registro quitado de esta sesión…» y estado vacío; «Borrar caché» → «Caché borrada (limpieza de disco pendiente para el próximo arranque).» + chip «Limpieza pendiente al reiniciar» + `clear-cache.flag`; «Borrar todo» → aviso combinado con las 4 acciones; reinicio con el mismo perfil → desaparecen `clear-cache.flag` y `cef/cache/blob.bin` (carpeta recreada vacía), historial vacío y chip apagado. Capturas `docs/capturas/despues-privacidad-borrar-datos-windows.png` y `docs/capturas/despues-descargas-abrir-windows.png`.
- **Reordenar pestañas con teclado y paleta (2026-12-22, PR #81, rama `feat/reordenar-pestanas-gabriel-windows`)**: `crates/jupiter-core/src/shortcuts.rs` añade `Command::MoveTabLeft`/`MoveTabRight` para `Ctrl+Mayús+Pág.Arriba`/`Ctrl+Mayús+Pág.Abajo` (+ test `moving_tabs_with_ctrl_shift_page_keys`; sin modificadores Alt; `Ctrl+Pág.` sigue cambiando de pestaña); `src/shortcuts.rs` despacha a `browser::move_active_tab(-1)`/`(1)`. `crates/jupiter-core/src/palette.rs`: `Action::MoveTabLeft`/`MoveTabRight`, `?action=move-tab-left/right`, filas «Mover pestaña a la izquierda/derecha» con iconos de flecha y atajos (+ asserts en `parse_action_covers_all`); `src/browser.rs::run_palette_action` los despacha. `browser::move_active_tab(delta)`: busca la activa, calcula el índice vecino (no-op en extremos), hace `st.tabs.swap(idx, target)`, `native_ui::refresh_tabs()` y `save_session()` inmediato; conserva ids, historial, estado y foco. **150 tests OK** (13 bin + 137 core; +1), release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal y 3 pestañas locales (`127.0.0.1:9457/page`, `page2`, `page3` abiertas por `argv`): `session.txt` inicial `active=2` con `page,page2,page3` → `move-tab-left` → `active=1` con `page,page3,page2` → `move-tab-right` → vuelve al orden original → `move-tab-left` y captura `docs/capturas/despues-reordenar-pestanas-windows.png` (barra: Nueva pestaña, Smoke Descargas, Smoke 3 activa, Smoke 2). Pendiente: arrastrar pestañas con el ratón. Fix de smoke: si la ventana arranca minimizada en segundo plano, `ShowWindow(SW_RESTORE)` antes de `shot-window.ps1`.
- **Modo incógnito real (2026-12-22, PR #82, rama `feat/modo-incognito-gabriel-windows`)**: `src/state.rs` añade `Tab.incognito` y `AppState.incognito_ctx: Option<RequestContext>`; `src/engine.rs::attach_view` crea bajo demanda con `request_context_create_context` un contexto CEF con `cache_path` vacío y `persist_session_cookies=0`, compartido por las pestañas privadas, y lo pasa como `request_context` a `browser_view_create` (si falla, la pestaña no se abre); `inject_password_helper` devuelve `false` en pestañas privadas. `src/browser.rs`: `open_tab_with(url, activate, incognito)` (usado por `open_tab`), `open_private_tab()` y `tab_is_incognito(tab_id)`; `close_tab` suelta `incognito_ctx` al cerrar la última privada y no apila privadas para Ctrl+Mayús+T; `session_snapshot` excluye privadas; `sleep_tick` y `sleep_active` no duermen a disco privadas; `update_tab_title`/`update_tab_url` no escriben historial ni títulos en marcadores e historial; los popups (`on_before_popup` en `client.rs` → `EngineEvent::NewTabRequested { url, activate, incognito }`) abren pestaña privada si nacen de una; `run_palette_action` añade `Action::PrivateTab`. `crates/jupiter-core/src/shortcuts.rs`: `VK_N`, `Command::NewPrivateTab` (`Ctrl+Mayús+N`; con Ctrl solo, Mayús solo o Alt no) + test `new_private_tab_shortcut`; `src/shortcuts.rs` despacha a `browser::open_private_tab`. `palette.rs`: `Action::PrivateTab`, `?action=private`, fila «Nueva pestaña privada» con `IC_PRIVATE` y atajo (+ assert); `native_ui.rs`: marca `◐` (color de acento), `tab_label` → «Nueva pestaña privada» con título vacío/`Nueva pestaña` y tooltip con aviso de modo privado. **151 tests OK** (13 bin + 138 core; +1), release sin warnings, `git diff --check` limpio; smoke CDP real con `LOCALAPPDATA`/`APPDATA`/`USERPROFILE` temporales, servidor local `127.0.0.1:9457` y lanzamiento con `https://jupiter.invalid/palette?action=private`: 2 targets (normal + privada); cookie `quien=a` y `localStorage.quien=a` puestos en la privada no se ven en la normal (`cookie:""`, `ls:null`); `history.txt` registra solo las visitas de la normal (`/page`, `/page3`; la privada visitó `/page` y `/page2` sin dejar entradas nuevas); `cookie_privada` sigue `quien=a; privada=soloaqui` tras navegar dentro de la privada mientras la normal queda vacía; `session.txt` tras 6,2 s solo lista `/page` de la normal; cerrar la última privada (`palette?action=close` desde la privada) deja la normal, abrir otra privada desde la normal (`palette?action=private`) y visitar `/page2` da `cookie:""`, `ls:null` (contexto recreado limpio); captura `docs/capturas/despues-incognito-windows.png` (barra: `○ Smoke Descargas`, `◐ Smoke 2` activa). Límite: la página Privacidad borra cookies/caché del perfil normal; las privadas se limpian al cerrarse y la pestaña privada no muestra un aviso dentro de la página (solo marca `◐` y tooltip en la barra); no es una ventana separada.
- **Socket Unix para instancia única en Linux/macOS (2026-12-22, PR #83, rama `feat/instancia-unica-linux-socket-gabriel-windows`)**: `src/single_instance.rs` añade `socket_file_name_for_dir`/`socket_path_for_dir` (`$XDG_RUNTIME_DIR` o `temp_dir()` + `jupiter-rs-<fnv1a 64>.sock`), `build_payload` (URLs saneadas + `__SHOW__`) y `enqueue_payload` (parseo, cola `PENDING` y tarea CEF `FlushPending`) compartidos con Windows; `forward_to_running` y `listen` `#[cfg(unix)]` con `UnixStream`/`UnixListener` (`listener.incoming()` en hilo `jupiter-single-instance`, timeout de lectura 500 ms, tope 64 KB, socket huérfano borrado antes de `bind`, permisos `0600`); `#[cfg(not(any(windows, unix)))]` deja `forward_to_running` en `false` y `listen` vacío. +1 test (`payload_builder_and_socket_names_are_stable`: payload con saltos normalizados, `__SHOW__`, nombre de socket estable/≤40 chars). **152 tests OK** (14 bin + 138 core), build release sin warnings, `git diff --check` limpio; regresión Windows: 1.ª instancia con `https://jupiter.invalid/privacy` y perfil temporal + 2.ª con `https://jupiter.invalid/downloads` → la 2.ª sale en 41 ms y la 1.ª muestra `Descargas`, `Privacidad` y `Nueva pestaña` (CDP 9337). **No verificado en Linux** (no hay toolchain Linux en esta PC; el código `cfg(unix)` usa solo `std` y se revisó a mano). Nota: se intentó añadir CI de GitHub Actions (`.github/workflows/ci.yml` para Windows+Linux) pero el push fue rechazado porque el token de `gh` no tiene el scope `workflow` (`gist, read:org, repo`); rama descartada y pendiente de que Gabriel ejecute `gh auth refresh -h github.com -s workflow` o cree el workflow desde la web.
- **Aviso de modo incógnito en la nueva pestaña (2026-12-22, PR #84, rama `feat/aviso-incognito-nueva-pestana-gabriel-windows`)**: `crates/jupiter-core/src/newtab.rs` añade `PRIVATE_CSS`, `render_page_with_mode(cfg, brand_tag, incognito)` (banner `.private-banner` con `role="status"`: «Modo incógnito · Esta pestaña no guarda historial, cookies ni sesión al cerrarla. Las descargas sí se guardan en disco.») y `page_url_for_mode`; `render_page`/`page_url` siguen siendo el modo normal. `src/newtab.rs` expone `page_url_for_mode`. `src/state.rs`: `newtab_cache_key(cfg, incognito)` incluye `priv`/`normal` y `new_tab_url_for(incognito)` (usado por `open_private_tab`, `Action::NewTab` en pestañas privadas y la recarga tras cambiar fondo en `newtab::handle_action` según `tab_is_incognito`); `new_tab_url()` sigue normal. 2 tests nuevos/ampliados (`newtab_cache_key_tracks_render_inputs` con clave privada distinta y `private_mode_adds_incognito_banner_only_when_requested`). **153 tests OK** (14 bin + 139 core), release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal y `palette?action=private`: de los 2 targets, solo la privada tiene `.private-banner` (`banner:true`, texto «MODO INCÓGNITO…») y la normal `banner:false`; captura `docs/capturas/despues-incognito-aviso-windows.png` (barra: `○ Nueva pestaña`, `◐ Nueva pestaña privada` activa, banner arriba y widgets). Limitación: el aviso solo está en la página de nueva pestaña privada; en webs visitadas queda la marca `◐` y el tooltip de la pestaña.
- **Exportar/importar ajustes (2026-12-22, PR #85, rama `feat/exportar-importar-ajustes-gabriel-windows`)**: `crates/jupiter-core/src/settings.rs` añade `EXPORT_URL` (`https://jupiter.invalid/settings/export`), `IMPORT_URL` (`.../import`), `KNOWN_CONFIG_KEYS`, `parse_import_text` (≤32 KB, sin NUL, líneas `clave=valor`, al menos una clave conocida; parsea con `config::parse_config`), `write_export_file`, `read_import_file`, `render_page_with_notice`/`page_url_with_notice` (aviso escapado `.notice`) y enlaces «Exportar ajustes»/«Importar ajustes» en el pie. Fachada `src/settings.rs`: `prompt_export` (diálogo `FileDialogMode::SAVE` con ruta por defecto `<Descargas>/jupiter-config.txt`), `prompt_import` (`OPEN`), callbacks `SettingsExportDialog`/`SettingsImportDialog` (`wrap_run_file_dialog_callback!`) que escriben/leen y navegan a Ajustes con aviso; `apply_config` centraliza estado/escudos/`config.txt`/refresco; `client.rs::on_before_browse` intercepta ambas URLs antes de la cadena interna. 3 tests nuevos (`import_text_roundtrips_format_and_rejects_garbage`, `export_and_import_files_roundtrip_and_reject_bad_input`, `page_links_export_and_import_and_escapes_notice`). **156 tests OK** (14 bin + 142 core), release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal y `palette?action=settings`: pie con enlaces `privacy`, `settings/export`, `settings/import`, `passwords`, `profiles`, `update`, `set?reset=1`; `location.href='https://jupiter.invalid/settings/export'` abre diálogo nativo `#32770` «Exportar ajustes (config.txt)» y `WM_CLOSE` lo cierra dejando `h1=Ajustes` y 6 procesos; `settings/import` abre «Importar ajustes (config.txt)» y se cierra igual. Sin probar la selección real de archivo en el diálogo moderno de Windows por mensajes (como en importaciones anteriores); la lógica de ida/vuelta y validación está cubierta por tests puros.
- **Solo HTTPS (HTTPS-only) opt-in (2026-12-22, PR #86, rama `feat/https-only-gabriel-windows`)**: `crates/jupiter-core/src/config.rs`: campo `Config.https_only` (default `false`, `https_only=0/1` en `config.txt`, comentario en `format_config`, clave en `parse_config`) y `https_upgrade_url(url, enabled) -> Option<String>` puro (solo `http://` si `enabled`; host público; respeta `localhost`, `*.localhost`, `*.local`, `::1`, IPv4 loopback/privada/enlace local/`0.0.0.0`; conserva ruta/query/puerto/userinfo; test con casos públicos y locales). `engine.rs::navigate` y `client.rs::on_before_browse` reescriben a https si está activo. `settings.rs`: fila «Solo HTTPS (HTTPS-only)» en la tarjeta Escudos con `https_only=1/0`, `apply_query_to` y `KNOWN_CONFIG_KEYS` (+ test de query/render/import). **158 tests OK** (14 bin + 144 core; +2), release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal y `config.txt` `https_only=1`: `http://127.0.0.1:9457/page` carga «Smoke Descargas» en `http://`, `http://example.com/` pasa a `https://example.com/` («Example Domain») y `http://127.0.0.1:9457/page2` sigue en `http://` («Smoke 2»). Límite: no muestra intersticial tipo Chrome si https falla; es opt-in y no hace prefetch/HSTS.
- **Accesibilidad básica en páginas internas (2026-12-22, PR #87, rama `feat/accesibilidad-basica-gabriel-windows`)**: `crates/jupiter-core/src/page_theme.rs` añade al `BASE_CSS` `:where(a,button,input,select,textarea,summary,[tabindex]):focus-visible{outline:2px solid var(--accent-text) !important;outline-offset:2px}` y `@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation-duration:.01ms !important;animation-iteration-count:1 !important;transition-duration:.01ms !important;scroll-behavior:auto !important}}` (+ test `base_page_css_includes_focus_visible_and_reduced_motion`); `aria-label` en `#q` de Historial («Buscar en el historial»), Marcadores («Buscar en marcadores»), Nueva pestaña (input `q`, «Buscar en la web o escribir una dirección»), Paleta («Buscar pestañas, marcadores, historial o escribir una orden») y allowlist de Escudos («Añadir dominio a la allowlist»). **159 tests OK** (14 bin + 145 core), release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal: Historial `aria-label` correcto, `lang="es"`, CSS con `:focus-visible` y `prefers-reduced-motion`; Nueva pestaña con su `aria-label`. Nota de plan: la paleta ya filtraba pestañas abiertas (no faltaba «búsqueda entre pestañas»); queda pendiente auditoría completa con lector de pantalla y arrastrar pestañas con ratón.
- **CI con GitHub Actions (2026-12-22, PR #88, rama `feat/ci-github-actions-gabriel-windows`)**: `.github/workflows/ci.yml` con `on: push master, pull_request, workflow_dispatch`, `permissions: contents: read`, `concurrency` cancelando el run anterior, `timeout-minutes: 60` y dos jobs: `windows-latest` (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2` key `windows`, `scripts\build.cmd test/build --release --locked`) y `ubuntu-latest` (`apt-get install cmake ninja-build gcc g++ clang`, `bash scripts/build.sh test/build --release --locked`, key `linux`). El primer push falló por falta del scope `workflow` en el token de `gh`; tras `gh auth refresh -h github.com -s workflow` (Gabriel) el primer run (`51120443838`) pasó Windows (7m0s en frío) y falló Linux con exit 126 por el bit ejecutable de `scripts/build.sh`; corregido a `bash scripts/build.sh` (`782d6b8`), el run `51122122689` terminó **OK en ambos**: Windows 2m27s (cacheado) y Linux 4m25s, con `145 passed` core + `14 passed` bin + `0 passed` doc-tests y `build --release --locked` limpio en los dos (aviso benigno Node 20 deprecation de `actions/checkout@v4`). Esto también compila y ejecuta los tests `cfg(unix)` del PR #83 en Linux (la prueba GUI en vivo de 2 instancias en Linux sigue pendiente). Sin cambios de código Rust: **159 tests** en local, `git diff --check` limpio. Release automática y firma de código siguen pendientes.
- **Licencia MIT y comunidad (2026-12-22, PR #89, rama `feat/licencia-comunidad-gabriel-windows`)**: antes no había `LICENSE` (los `Cargo.toml` no tenían `license` ni `repository`). Se añade `LICENSE` MIT (Copyright 2026 Gabriel Molletones), `license = "MIT"` + `repository = "https://github.com/gabrielmolletones19-star/jupiter-rs"` en `Cargo.toml` y `crates/jupiter-core/Cargo.toml` (`cargo metadata --locked` los muestra MIT; no cambió `Cargo.lock`), `THIRD-PARTY-NOTICES.md` (CEF/Chromium BSD-3-Clause y `CREDITS.html`; crates MIT/Apache-2.0 con `adblock` MPL-2.0, `ring` ISC+Apache, Unicode-3.0, etc.; subconjunto de EasyList en `resources/filters.txt` bajo CC BY-SA 3.0/GPLv3 con atribución; `sculta-3d` GPL-3.0 solo herramienta opcional de desarrollo), `SECURITY.md` (reporte privado GitHub Security Advisories + notas de seguridad del diseño), `.github/ISSUE_TEMPLATE/{bug_report.md,feature_request.md,config.yml}`, `.github/PULL_REQUEST_TEMPLATE.md`, badges CI/MIT y secciones «Feedback, errores y comunidad» y «Licencia» en `README.md`, sección 0 de comunidad/licencia/CI en `CONTRIBUTING.md` y `docs/REFERENCIA-YTM-RS.md` corregido (ya no dice «sin licencia»). **159 tests OK** (14 bin + 145 core), release sin warnings, `git diff --check` limpio. Nota: EasyList y uBlock filters conservan su licencia propia; el código propio del repo queda MIT.
- **Release automática para tags v* (2026-12-22, PR #90, rama `feat/release-automatica-gabriel-windows`)**: `.github/workflows/release.yml` (`on: push tags v*` y `workflow_dispatch` con `tag` opcional y `publish` booleano `false` por defecto; `permissions: contents: write`; `concurrency` sin cancelar; job `windows-latest`, timeout 60 min). Pasos: resolver tag/publish/version desde `Cargo.toml` (falla si tag no coincide con `v<version>` o publish sin tag), tests, build release, `choco install innosetup --no-progress -y`, `scripts\package-windows.ps1 -SkipBuild -Installer` + comprobar que existe `JupiterRust-setup-<version>.exe`, `SHA256SUMS.txt` con hashes de zip/setup y resumen del job, `actions/upload-artifact@v4` (14 días) y `gh release create <tag> ... --generate-notes` con `GITHUB_TOKEN` si `PUBLISH=true`. README: sección `## Capturas` (inicio con widgets, modo incógnito, Doom, Privacidad) y `## Release automática`. **159 tests OK** en local, `git diff --check` limpio; validación dry-run (workflow_dispatch publish=false) y release v0.2.0 pendientes tras merge.
- **Versión 0.2.0 y CHANGELOG (2026-12-22, PR #91, rama `release/v0.2.0-gabriel-windows`)**: bump de versión en `Cargo.toml`, `crates/jupiter-core/Cargo.toml` y `Cargo.lock` (`0.2.0`); `installer/jupiter-rs.iss` `AppVersion` por defecto `0.2.0`; `CHANGELOG.md` nuevo con novedades v0.2.0 (PR #78–#90) y v0.1.0; badge de release y nota de «última prevista: v0.2.0» en README; cherry-pick del commit de docs/capturas de PR #90 que no entró en el merge. **159 tests OK** (14 bin + 145 core), release sin warnings con `--locked`, `git diff --check` limpio. Tras merge: tag `v0.2.0` → ejecución real de `release.yml` (publica release); pendiente anotar run/digests en `docs/BENCHMARK.md`.
- **Licencia de atribución visible JRAL-1.0 (2026-12-22, PR #92, rama `feat/licencia-atribucion-gabriel-windows`)**: decisión de Gabriel: si alguien usa Jupiter Rust (incluso para lucro) debe dar crédito/mención visible. Se sustituye `LICENSE` MIT por **Jupiter Rust Attribution License 1.0** (`JRAL-1.0`, español, 8 secciones: permiso comercial/derivados con condiciones; atribución visible obligatoria en «Acerca de»/«Créditos»/«Licencias», docs, webs o marketing con ejemplo «Basado en Jupiter Rust — © 2026 Gabriel Molletones»; conservar avisos/cambios/terceros; permiso aparte por escrito si no cabe atribución visible; marcas; terminación con cura de 30 días; garantía/ responsabilidad; aceptación). `Cargo.toml` y `crates/jupiter-core/Cargo.toml` pasan de `license = "MIT"` a `license-file = "LICENSE"` / `"../../LICENSE"` (`cargo metadata --locked` muestra `license_file`; `license = null`). Actualizados `README.md` (badge «Attribution required» y sección de licencia + feedback), `THIRD-PARTY-NOTICES.md` (código/icono/scripts propios bajo JRAL-1.0; terceros sin cambios), `CONTRIBUTING.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `CHANGELOG.md`, `docs/REFERENCIA-YTM-RS.md` y `scripts/package-windows.ps1` (copia `LICENSE` y `THIRD-PARTY-NOTICES.md` al payload/portable/instalador). **159 tests OK** (14 bin + 145 core), release sin warnings, `git diff --check` limpio. Aviso: es una licencia personalizada (no OSI/SPDX; GitHub la mostrará como Other/View license); si más adelante se busca adopción empresarial/estándar, revisar con asesoría legal o pasar a Apache-2.0 + NOTICE.
- **Autoría y citación (2026-12-22, PR #93, rama `feat/autoria-citacion-gabriel-windows`)**: `AUTHORS.md` nuevo (Gabriel Molletones, perfil GitHub, repo, historial de commits/PRs/releases como prueba pública de autoría y JRAL-1.0), `CITATION.cff` (CFF 1.2.0: título, versión 0.2.0, fecha 2026-12-22, autor, repo, license-url a LICENSE, palabras clave, abstract en español) y línea de autor en README. Sin cambios de código Rust: **159 tests OK** (14 bin + 145 core), `git diff --check` limpio. Objetivo del autor: portafolio/curriculum, comunidad de feedback sin lucro por ahora y exigir crédito visible a quien reutilice.
- **Release v0.2.0 publicada (2026-12-22, PR #94, rama `docs/release-v0.2.0-gabriel-windows`)**: dry-run del workflow de release (`workflow_dispatch`, `publish=false`, run `51128072629`) **OK en 14m51s** (tests, build, Inno Setup 6, `package-windows.ps1 -SkipBuild -Installer`, `SHA256SUMS.txt`, artifact; `Publish GitHub Release` omitido). Tag anotado `v0.2.0` empujado sobre `master` `4ea382d` → run `51131407741` **OK en 6m24s** con publicación: https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0 (no draft, no prerelease, `published_at` 2026-12-22T18:11:53Z). Assets: `JupiterRust-0.2.0-portable.zip` 198 751 295 B digest GitHub `sha256:bc244b820e5f95b1efa3c4621b08e132b6552f5f6f09fc306ff4d3120d231c37`; `JupiterRust-setup-0.2.0.exe` 144 636 186 B digest `sha256:af7a18fb597e854c65d8a44a8c85ed16d167da8fa1de482f116eb47033bf0b95`; `SHA256SUMS.txt` 193 B descargado y coincide con ambos hashes. El paquete incluye `LICENSE` y `THIRD-PARTY-NOTICES.md` (cambio de `package-windows.ps1` en PR #92), y `master` en el tag tiene JRAL-1.0 + `AUTHORS.md` + `CITATION.cff`. README (sección Release automática + Distribución), CHANGELOG, ESTADO, PLAN-EJECUCION, PLAN-RAMAS, MAPA y BENCHMARK actualizados. **159 tests OK** en local.
- **Barra más cuidada + i18n fase 3 (2026-12-22, PR #102, rama `feat/barra-i18n-fase3-gabriel-windows`)**: `native_ui.rs` cambia el gap de 6 a 7 px + panel divisor de 1 px (`0xFF1B2238`), toolbar `inside_border_horizontal_spacing: 16`/`vertical: 8`, tabstrip spacing 4 y padding 12. `privacy.rs` (render + `clear()` con avisos traducidos), `shields_page.rs` (render y `bars_html` con categorías traducidas), `history.rs` y `bookmarks.rs` (render + JS con `js_bundle`: locale de fecha y mensajes de vacío); catálogos con bloques `privacy.*`, `shields.*`, `history.*`, `bookmarks.*` y tests de render en en/ru. **176 tests OK**, release sin warnings.
- **UI tipo Brave: barra, menú ☰ y Ajustes (2026-12-22, PR #101, rama `feat/menu-ajustes-barra-gabriel-windows`)**: `native_ui.rs` separa pestañas (42 px) y toolbar (58 px) con un panel espaciador de 6 px y más padding; añade `Icon::Menu`, `Action::OpenAppMenu`, `open_app_menu()` (construye `MenuModel` con `AppMenuDelegate` y `Window::show_menu` anclado a `(win.right-14, win.top+106)` en `TOPRIGHT`) y `run_app_menu_command()` con nuevas acciones (`browser::print_active`, contraseñas, perfiles, actualizaciones, acerca de, salir). `crates/jupiter-core/src/settings.rs` cambia el render a shell con sidebar de 7 secciones + buscador + secciones ocultas; `SETTINGS_SCRIPT` alterna pestañas, filtra `.row`/`.theme-card` (incluidos formularios `.never-form` y `set-no-results`) y añade `#view=<sección>` a los enlaces `https://jupiter.invalid/set?…`; `src/settings.rs` parsea `#view=` y recuerda `LAST_VIEW` en `page_url`/`page_url_with_notice`. **173 tests OK**, release sin warnings; smoke CDP (sidebar/búsqueda/idioma con `#view=idioma`) y revisión de capturas de barra, menú ☰ y Ajustes.
- **i18n fase 2: Nueva pestaña y Paleta (2026-12-22, PR #100, rama `feat/i18n-fase2-newtab-paleta-gabriel-windows`)**: `i18n::js_string` + `js_bundle(lang, keys)` generan `<script>window.__JUPITER_I18N={…};</script>` (escapando `<`, `>`, `&`, comillas y controles) para los textos dinámicos; `newtab.rs` usa `cfg.lang()`, `tr()` y `NEWTAB_JS_KEYS` (reloj, Pomodoro, sonidos y clima; `WEATHER_SCRIPT` traduce códigos, errores y `language=` del geocoding); `palette.rs` guarda en `ACTIONS` claves de etiqueta/descripción, traduce grupos/pills/footer y `PALETTE_JS_KEYS` (Abrir/Buscar, avisos y contador `{0} resultado(s)`); `page_theme::accent_label`/`background_label` traducen acentos/fondos en Nueva pestaña y Ajustes; tests de existencia de todas las claves JS/acciones en los 3 catálogos. **172 tests OK** (14 bin + 158 core), release sin warnings; smoke CDP de la Nueva pestaña en inglés y ruso (texto completo traducido, fecha localizada, tooltip y controles actualizados por JS).
- **Identificación como Google Chrome (2026-12-22, PR #99, rama `feat/identificacion-chrome-whatsapp-gabriel-windows`)**: `src/client.rs` añade `CHROME_MAJOR = "158"` y `apply_chrome_client_hints(&Request)` (llamada al principio de `AdblockHandler::on_before_resource_load`), que reemplaza `Sec-CH-UA` y, si existe, `Sec-CH-UA-Full-Version-List` con la marca `Google Chrome` (más `Chromium` y `Not_A Brand`); `src/app.rs` añade `CHROME_UA_DATA_SCRIPT` y lo evalúa en `on_context_created` para todos los marcos antes del script de YouTube/media, redefiniendo `navigator.userAgentData` con `brands`, `platform`, `mobile`, `getHighEntropyValues(hints)` (arquitectura, bitness, formFactors, model, platformVersion, uaFullVersion, fullVersionList, wow64) y `toJSON`, tomando la versión del UA. Smoke con servidor local de eco: cabeceras `sec-ch-ua: "Google Chrome";v="158", "Chromium";v="158", "Not_A Brand";v="24"` y `user-agent` Chrome/158; `navigator.userAgentData.brands` con Google Chrome y `getHighEntropyValues` OK. WhatsApp Web (`https://web.whatsapp.com/`): tras ~25 s muestra la pantalla de inicio de sesión completa (`Scan to log in`, `Link with phone number instead`, `Log in with phone number`, `Get started`), sin mensaje de navegador no soportado. **167 tests OK**, release sin warnings. Nota: no se probó un login real; pendiente validar QR/vinculación con cuenta real cuando Gabriel quiera.
- **Idiomas es/en/ru (2026-12-22, PR #98, rama `feat/i18n-es-en-ru-gabriel-windows`)**: motor i18n sin dependencias en `jupiter-core` con catálogos embebidos; `match_locale` mapea por prefijo (`es-ES`, `es_419`, `es_AR.UTF-8`, `en-US`, `en_GB`, `ru-RU`…), `resolve("auto", locale)` usa el locale del sistema (neutro → español; no soportado → inglés), `t`/`tf` interpolan `{0}`… con cascada; `Config.language` (`auto|es|en|ru`, por defecto `es`) se parsea/formatea en `config.txt`, entra en `KNOWN_CONFIG_KEYS` y en `apply_query_to`; Ajustes tiene tarjeta **Idioma** con Automático (nombre detectado), Español, English y Русский; `browser::init` y `settings::apply_config` fijan `i18n::set_active` y `native_ui::refresh_language()` reaplica textos fijos (más `refresh_all()` para dinámicos). Traducidos barra nativa (botones, pestañas, cerrar, buscar, marcadores, Escudos, Memory Saver, Descargas), menú contextual, Ajustes (textos, formularios, enlaces y avisos de exportar/importar) y Descargas (página, estados, botones, tooltip y avisos). **167 tests OK** (14 bin + 153 core), release sin warnings; smoke con CDP y UI Automation (ver `docs/BENCHMARK.md`).
- **Descargas: pausar/reanudar/cancelar (2026-12-22, PR #96, rama `feat/descargas-pausar-reanudar-cancelar-gabriel-windows`)**: `crates/jupiter-core/src/downloads.rs` añade `DownloadState::Paused` (`Pausada`), `DownloadAction::{Pause,Resume,Cancel}(u32)`, parseo de `pause|resume|cancel?id=N`, `download_name`, `mark_paused`/`mark_canceled` (transiciones locales solo desde `InProgress`/`Paused`), `update_download(..., paused)` y render con botones Pausar/Cancelar (en curso) o Reanudar/Cancelar (pausada), barra de progreso visible en pausa, estilos `.dl-state.pause`/`.dl-btn.danger` y tooltip con pausadas. `src/downloads.rs` guarda el `DownloadItemCallback` de CEF por id en un `thread_local!` (hilo UI) y ejecuta `pause()`/`resume()`/`cancel()`; `src/client.rs` lo registra/suelta según `complete|canceled|interrupted` y pasa `item.is_paused()`; `src/engine.rs` amplía `EngineBackend::update_download` con `paused` (real, fake y test). **160 tests OK** (14 bin + 146 core), release sin warnings, `git diff --check` limpio; smoke en vivo con servidor HTTP local lento + CDP: pausar (archivo congelado), reanudar (crece), cancelar (estado CANCELADA, botones fuera, parcial borrado).
- **Accesibilidad nativa UIA en la barra (2026-12-22, PR #95, rama `feat/accesibilidad-barra-nativa-gabriel-windows`)**: `src/native_ui.rs` añade `set_accessible_name` a todos los `LabelButton` nativos: orbe/Jupiter, nueva pestaña, atrás, adelante, recargar, marcador (dinámico quitar/añadir), mantener despierta, dormir, Memory Saver (dinámico sueños/MB), Descargas (dinámico total/% en curso), Escudos (dinámico texto), Ajustes, búsqueda prev/next/cerrar y etiqueta de resultados (dinámico `Resultados de búsqueda: x / y`); pestañas con `Pestaña activa/dormida: <título> (privada)` y botón cerrar `Cerrar pestaña <título>`; botones de marcadores de la barra (`Marcador: <título>`) y "+N" (`Ver todos los marcadores`). **159 tests OK** (14 bin + 145 core), release sin warnings, `git diff --check` limpio; smoke real con UI Automation de Windows sobre el exe final: 14 botones con nombres legibles (Jupiter: nueva pestaña, Atrás (Alt+Izquierda), Adelante (Alt+Derecha), Recargar página, Añadir a marcadores, Memory Saver: 0 pestañas dormidas ~0 MB liberados (abrir Ajustes), Descargas: 0 en esta sesión (abrir página de Descargas), Ajustes (Ctrl+,), etc.), app viva. **GPU confirmada en Victus**: CDP `SystemInfo.getInfo` → `glRenderer: ANGLE (AMD, AMD Radeon(TM) Graphics (0x00001681) Direct3D11 vs_5_0 ps_5_0, D3D11-32.0.21045.35002)`, `skiaBackendType: GraphiteDawnD3D11`, GPUs AMD Radeon Graphics + AMD Radeon RX 6550M + Microsoft Basic Render Driver; proceso `gpu-process` con `--disable-direct-composition` y sin `--disable-gpu`.
- **Plan vigente**: [`docs/PLAN-EJECUCION.md`](PLAN-EJECUCION.md) (mapa completo de avances,
  pendientes, ramas/worktrees, protocolo de medición y recuperación de contexto) y
  [`docs/PLAN-RAMAS.md`](PLAN-RAMAS.md) (reglas, main CEF + WebView2 Windows + laboratorio
  `experiments/servo-shell`).
- **DevTools e inspección en `EngineBackend` (2026-12-21, PR #30 mergeado, `c9032bf`, `38a0a0a`)**: el
  trait neutral suma `show_dev_tools(tab_id, inspect: Option<(i32, i32)>)` y
  `toggle_dev_tools(tab_id)`; `CefBackend` resuelve el `Browser` con `browser_for(tab_id)`
  (soltando el Mutex antes de tocar CEF) y factoriza `open_dev_tools` con
  `BrowserSettings`/`DevToolsClient`/`Point`; `browser.rs` añade `tab_id_for_browser(&Browser)`
  sobre `st.browser_to_tab` y `toggle_devtools`/`open_devtools` delegan en el backend;
  `TabContextMenuHandler::on_context_menu_command` resuelve el `tab_id` y llama
  `show_dev_tools(tab_id, Some((x, y)))` (si no hay pestaña asociada no hace nada); se retiran
  `show_dev_tools_for` y `active_browser`. `FakeBackend`/`Call` cubren `ShowDevTools` con
  `Some((12, 34))` y `None` y `ToggleDevTools`; **84 tests OK** (44 bin + 40 core), release
  sin warnings. Sin smoke en vivo (refactor sin cambio de comportamiento). Quedan en el carril
  `EngineBackend`: ciclo de vida de vista/pestaña, inyección/descargas/permisos, ventana/sesión
  y backends WebView2/Servo.
- **Memoria en `jupiter-core` (2026-12-21, PR #32 mergeado, `0e3d54f`, código `c0490bf`)**: `src/memory.rs`
  se mueve a `crates/jupiter-core/src/memory.rs` (`pub mod memory;`, entre `html` y
  `page_state`); `src/main.rs` quita `mod memory;` y reexporta `memory` desde `jupiter_core`
  (`config, memory, page_state, shields`), así los call sites `crate::memory::*` de
  `browser.rs`/`native_ui.rs` no cambian. Conserva intactos FFI Windows
  (`GlobalMemoryStatusEx`), lectura `/proc` en Linux, lógica y los 3 tests; sin dependencias
  nuevas ni CEF/UI. **84 tests OK** (41 bin + 43 core; antes 84 = 44 bin + 40 core), release
  sin warnings, `git diff --check` limpio; sin cambio de rendimiento. Siguiente: reutilizar
  `memory` (ya extraído) en Servo S2b y seguir con `EngineBackend` (ciclo de vida/
  inyección/descargas/ventana) y producto.
- **Descargas en `jupiter-core` (2026-12-21, PR #34 mergeado, `c53c3f4`, `a71a01e`)**: `src/downloads.rs` se mueve a
  `crates/jupiter-core/src/downloads.rs` (`pub mod downloads;`, entre `config` y `games`),
  sin CEF ni estado global de CEF; `render_page(records, dir, cfg, brand_tag)` usa
  `page_theme::page_start_config`/`brand` y `page_url(cfg, brand_tag)` usa `html::data_url`.
  `src/downloads.rs` queda como fachada CEF fina que reexporta `begin_download`,
  `update_download`, `summary`, `indicator_text` y `tooltip_text` e inyecta
  `page_theme::current_config()` + `BRAND_TAG`; `browser.rs`/`client.rs`/`native_ui.rs` no
  cambian. Se conservan `DownloadState`/`DownloadRecord`, textos, lógica (`download_dir`,
  `sanitize_filename`, `unique_path_with`, `begin_download`, `update_download`, `list`,
  `summary`, `indicator_text`, `tooltip_text`) y los 3 tests existentes, más 1 test puro de
  tema/marca; se retira `page_theme::page_start` de la fachada CEF por quedar sin uso (sin
  warnings). **85 tests OK** (38 bin + 47 core; antes 84 = 41 bin + 43 core), release sin
  warnings, `git diff --check` limpio; sin cambio de rendimiento. Pendientes reales: reutilizar
  `downloads` (ya extraído) y el resto del núcleo en Servo S2b, y seguir con `EngineBackend`
  (ciclo de vida/inyección/permisos/ventana) y producto.
- **Nueva pestaña en `jupiter-core` (2026-12-21, PR #36 mergeado, `c1f5ad0`, `4b2b040`)**: `src/newtab.rs` se mueve a
  `crates/jupiter-core/src/newtab.rs` (`pub mod newtab;`, entre `memory` y `page_state`), sin
  CEF ni estado global; `render_page(cfg, brand_tag)` usa
  `page_theme::page_start_config`/`search_icon`/`BACKGROUNDS` y solo parametriza la etiqueta
  del `<span class="pill">` (`escape_attr(brand_tag)`), de modo que con `brand_tag ==
  "RUST · CEF VIEWS"` el HTML/CSS/JS queda byte a byte igual; `page_url(cfg, brand_tag)` usa
  `html::data_url` y `apply_action_to(cfg, query)` queda puro. `src/newtab.rs` es fachada CEF
  fina que reexporta `ACTION_PREFIX`/`TITLE`/`apply_action_to`, conserva `PAGE_BRAND_TAG =
  "RUST · CEF VIEWS"`, `render_page(&Config)` (usada por la prueba de `state.rs`), `page_url()`
  y `handle_action(url)` con `state::STATE`/`config::save`; `client.rs`/`state.rs`/`browser.rs`
  no cambian. Se retira de `src/page_theme.rs` el reexport `search_icon` que quedó sin uso en la
  fachada. Se mueven los 4 tests puros de `newtab` y se añade 1 test puro de marca
  parametrizable/escapada: **86 tests OK** (34 bin + 52 core; antes 85 = 38 bin + 47 core),
  release sin warnings, `git diff --check` limpio; sin cambio de rendimiento. PR #36 mergeado,
  sin merge.
- **Ajustes en `jupiter-core` (2026-12-21, PR #38 mergeado, `126b993`, `d67c2e5`)**: `src/settings.rs` se mueve a
  `crates/jupiter-core/src/settings.rs` (`pub mod settings;`, entre `page_theme` y `shields`),
  sin CEF ni estado global; `render_page(cfg, brand_tag)` usa
  `page_theme::page_start_config("Ajustes", PAGE_STYLE, cfg)` y `page_theme::brand(brand_tag)`
  (HTML/CSS/JS byte a byte igual con `"Rust · CEF"`), `page_url(cfg, brand_tag)` usa
  `html::data_url` y `apply_query_to` queda puro e intacto (reset, memory_saver,
  sleep_after_secs, min_free_mb, sleep_never_add/remove, search_engine, shields_enabled,
  show_bookmarks_bar, page_theme, accent y mica). `src/settings.rs` queda como fachada CEF fina:
  `page_url()` inyecta `page_theme::current_config()` + `BRAND_TAG`; `handle_action(url)` aplica
  `apply_query_to`, actualiza `state::STATE`/escudos bajo lock, suelta el Mutex antes de
  `config::save` y llama a `native_ui::refresh_all()`/`apply_window_theme()`. `client.rs`/
  `browser.rs`/`state.rs` no cambian. Se retiran de `src/page_theme.rs` los reexports
  `ACCENTS`/`BACKGROUNDS` sin uso. Se mueven los 4 tests puros de Ajustes y se añade 1 test puro
  de marca parametrizable: **87 tests OK** (30 bin + 57 core), release sin warnings,
  `git diff --check` limpio; sin cambio de rendimiento. Mergeado en PR #38. Pendientes reales:
  reutilizar `settings` y el resto del núcleo en Servo S2b, `EngineBackend`
  (ciclo de vida/inyección/permisos/ventana) y producto.
- **Autocompletado en `jupiter-core` (2026-12-21, PR #40 mergeado, `2e191ea`, `13e4907`, rama
  `feat/core-autocomplete-gabriel-windows`)**: `src/autocomplete.rs` se mueve a
  `crates/jupiter-core/src/autocomplete.rs` (`pub mod autocomplete;`, antes de `bookmarks`),
  sin CEF/UI/estado ni dependencias nuevas; los `use crate::bookmarks::Bookmark` y
  `crate::history::HistoryEntry` resuelven dentro del core. `src/main.rs` quita
  `mod autocomplete;` y reexporta `pub use jupiter_core::{autocomplete, config, memory,
  page_state, shields}`; `native_ui.rs` y `state.rs` siguen usando `crate::autocomplete::...`
  sin cambios. Se retiran los reexports `Bookmark`/`HistoryEntry` sin uso de las fachadas CEF
  `src/bookmarks.rs`/`src/history.rs`. `Suggestion`, `MAX_SUGGESTIONS`, `suggestions`, helpers
  y sus 5 tests quedan intactos: **87 tests OK** (25 bin + 62 core), release sin warnings,
  `git diff --check` limpio; sin cambio de rendimiento. Mergeado en PR #40. Pendientes reales:
  reutilizar `autocomplete` y el resto del núcleo en Servo S2b, `EngineBackend`
  (ciclo de vida/inyección/permisos/ventana) y producto.
- **Página de Escudos en `jupiter-core` (2026-12-21, PR #42 mergeado, `1437dc0`, `a22eb35`, rama
  `feat/core-shields-page-gabriel-windows`)**: `src/shields_page.rs` se mueve a
  `crates/jupiter-core/src/shields_page.rs` (`pub mod shields_page;`, después de `shields`),
  sin CEF ni estado global; `parse_action`, `render_page`, `page_url` y `apply_action_to`
  quedan puros (marca parametrizable con `page_theme::brand(brand_tag)`; HTML/CSS/JS igual
  con `"Rust · CEF"`). `src/shields_page.rs` queda como fachada CEF fina: `page_url(site)`
  copia config y Shields bajo `state()`, suelta el Mutex antes de renderizar y usa
  `BRAND_TAG` + `html::data_url`; `handle_action(url)` usa `parse_action`, actualiza
  `STATE`/`shields`, guarda `config.txt`, resetea stats si toca y llama a
  `native_ui::refresh_all()` tras soltar el lock. Se retiran `page_start_config`/`brand` sin
  uso de `src/page_theme.rs` y `html_data_url` sin uso de `src/state.rs`. Se mueven los 3
  tests de Escudos y se añade 1 puro de marca/`parse_action`: **88 tests OK** (22 bin + 66
  core), release sin warnings, `git diff --check` limpio; sin
  cambio de rendimiento. Mergeado en PR #42. Pendientes reales: reutilizar `shields_page` y
  el resto del núcleo en Servo S2b, `EngineBackend` (ciclo de vida/inyección/permisos/
  ventana) y producto; quedaban en el binario `favicon` (movido en PR #44) y utilidades CEF.
- **Descargas y permisos en `EngineBackend` (2026-12-21, PR #48 mergeado, rama
  `feat/engine-downloads-gabriel-windows`, código `4abd391`)**: el trait neutral suma
  `begin_download(tab_id, id, url, suggested) -> Option<String>`,
  `update_download(tab_id, id, url, suggested, received, total, percent, complete, canceled,
  interrupted)` y `allow_permission(tab_id, kind) -> bool`. `CefBackend::begin_download` delega
  en `crate::downloads::begin_download` y convierte la ruta a `String`;
  `CefBackend::update_download` delega en `crate::downloads::update_download`; `allow_permission`
  acepta solo `"multiple_downloads"`. `src/client.rs`: `TabClient::download_handler`/
  `permission_handler` pasan `self.tab_id`; `TabDownloadHandler` guarda `tab_id` y usa el
  backend en `on_before_download`/`on_download_updated` (conserva `can_download=1`, `cont(ruta,
  0)` e `refresh_downloads_indicator()`); `TabPermissionHandler` guarda `tab_id` y consulta
  `allow_permission(tab_id, "multiple_downloads")` manteniendo el cast `get_raw() as u32`
  compatible Windows/Linux; permisos no múltiples devuelven `0`. `FakeBackend`/`Call` con
  `BeginDownload`/`UpdateDownload`/`AllowPermission` y test de despacho ampliado (incluye
  `"multiple_downloads"` y `"geolocation"`). Sin cambios en `browser.rs`, `native_ui.rs` ni la
  lógica de `downloads.rs`. **88 tests OK** (18 bin + 70 core; sin cambio de conteo), release
  sin warnings, `git diff --check` limpio; sin smoke en vivo (refactor sin cambio de
  comportamiento). Quedan en el carril `EngineBackend`: ciclo de vida de vista/pestaña,
  ventana/sesión y backends WebView2/Servo.
- **Inyección de Escudos y restauración de snapshot en `EngineBackend` (2026-12-21, PR #46 mergeado, rama
  `feat/engine-load-hooks-gabriel-windows`, código `8d76fd8`)**: el trait neutral suma
  `inject_shields(tab_id) -> bool` y `restore_snapshot(tab_id) -> bool`; `CefBackend::inject_shields`
  lee la URL del frame principal, clona `shields` de `state()` soltando el Mutex antes de tocar
  CEF y ejecuta `page_injection` con origen `jupiter://shields/page.js`; `restore_snapshot`
  consume `take_restore_snapshot(tab_id)`, genera `restore_script(&snapshot)` y lo ejecuta con
  origen `jupiter://memory/restore.js` (devuelve `false` si no hay snapshot). `src/client.rs`:
  retirado el free function `inject_shields_page`; `TabLoadHandler` se queda solo con `tab_id`
  (`TabClient::load_handler` pasa solo `self.tab_id`; `TabClient` conserva `shields` para
  `TabRequestHandler`/`AdblockHandler`), `on_load_start` filtra frame principal y llama
  `inject_shields`, y `on_load_end` filtra frame principal y llama primero `restore_snapshot` y
  después `inject_shields` (sin inyectar en subframes). `FakeBackend`/`Call` con
  `InjectShields(u32)` y `RestoreSnapshot(u32)` y test de despacho ampliado. **88 tests OK**
  (18 bin + 70 core; sin cambio de conteo), release sin warnings, `git diff --check` limpio; sin
  smoke en vivo (refactor sin cambio de comportamiento). Quedan en el carril `EngineBackend`:
  ciclo de vida de vista/pestaña, descargas/permisos, ventana/sesión y backends WebView2/Servo.
- **Favicons en `jupiter-core` (2026-12-21, PR #44 mergeado, `9901b1c`, `549ddee`, rama
  `feat/core-favicon-gabriel-windows`)**: `src/favicon.rs` se mueve a
  `crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre `downloads` y `games`) y se
  reexporta en `src/main.rs` (`pub use jupiter_core::{autocomplete, config, favicon, memory,
  page_state, shields}`); `browser.rs`, `native_ui.rs` y `state.rs` siguen usando
  `crate::favicon::...` sin cambios. Sin CEF/UI/estado ni dependencias nuevas fuera de las que
  ya usaba: `image = { version = "0.25", default-features = false, features = ["ico", "png",
  "jpeg", "gif", "webp"] }` pasa a `crates/jupiter-core/Cargo.toml` y el binario queda solo con
  `cef` + `jupiter-core` (se retiran `image`, `base64` y `ureq`); `Cargo.lock` actualizado.
  Quedan intactos `FaviconData`, `MAX_BYTES`/`MAX_CANDIDATES`/`FETCH_TIMEOUT`, `origin_of`,
  `candidates`, `data_url_bytes`, `fetch_bytes`, `decode_icon`, `premultiply`, `fetch`, caché,
  `User-Agent`, límites y los 4 tests existentes; solo se ajusta el comentario de cabecera para
  no presentarlo como exclusivo de CEF (`CefImage`, WebView2, Servo). **88 tests OK** (18 bin +
  70 core; antes 22 bin + 66 core), release sin warnings, `git diff --check` limpio; sin
  cambio de rendimiento. Pendientes reales: reutilizar todo el núcleo (incluido `favicon`) en
  Servo S2b, `EngineBackend` (ciclo de vida/inyección/permisos/ventana) y producto; en el
  binario quedan utilidades CEF (`browser.rs`, `client.rs`, `native_ui.rs`, `engine.rs`,
  `state.rs`, etc.) y ya no quedaban módulos puros extraíbles evidentes.
- **YouTube y atajos puros en `jupiter-core` (2026-12-21, PR #50 mergeado, rama
  `feat/core-shortcuts-youtube-gabriel-windows`, código `6d66cc7`)**: `src/youtube.rs` se mueve
  a `crates/jupiter-core/src/youtube.rs` (`pub mod youtube;`, después de `shields_page`) con
  `YT_ADBLOCK_SCRIPT` y su comentario idénticos byte a byte; `src/main.rs` quita `mod youtube;`
  y reexporta `youtube` (`pub use jupiter_core::{autocomplete, config, favicon, memory,
  page_state, shields, youtube};`), así que `src/app.rs` sigue usando
  `crate::youtube::YT_ADBLOCK_SCRIPT` sin cambios. La parte pura de `shortcuts` pasa a
  `crates/jupiter-core/src/shortcuts.rs` (`pub mod shortcuts;`, entre `shields_page` y
  `youtube`): constantes privadas de modificadores/teclas virtuales, `Command` (mismos
  variantes) y `command_for` idénticos, con los 10 tests puros de `command_for`. `src/shortcuts.rs`
  queda como fachada CEF: `pub use jupiter_core::shortcuts::{Command, command_for};`,
  `handle` (filtro KEYUP/CHAR y `FLAG_IS_REPEAT`) y `run` con el mismo despacho a
  `browser`/`native_ui`, conservando solo el test de `handle`. Sin dependencias nuevas ni CEF
  en el core. **88 tests OK** (18 bin + 70 core; sin cambio de conteo: 10 tests de atajos pasan
  de la fachada al core), build release sin warnings, `git diff --check` limpio; sin cambio de
  rendimiento. Pendientes reales: reutilizar todo el núcleo (ahora también `youtube` y la lógica
  pura de `shortcuts`) en Servo S2b, completar `EngineBackend` (ciclo de vida de vista/pestaña
  y ventana/sesión; inyección/snapshot/descargas/permisos/DevTools ya hechos) y producto.

## Integrado en `master` (PRs #8–#13, 2026-12-19)
- **#8 — Inicio con widgets, acentos/fondos y Mica** (`newtab.rs`, `page_theme.rs`,
  `config.rs`, `settings.rs`, `native_ui.rs`, `win_chrome.rs`): reloj (minutos; clic = segundos),
  Pomodoro, 4 sonidos Web Audio locales, 6 accesos, fondos aurora/OLED/océano/atardecer,
  5 acentos, tarjeta Apariencia y Mica best-effort Windows (`mica=1`). 61 tests; Linux/Xvfb
  457 MiB PSS / 3,0 % CPU; audio real y Mica validados en Windows el 2026-12-21 (ver sección).
  Capturas `despues-inicio-widgets.png`, `despues-inicio-acento.png`, `despues-ajustes-apariencia.png`.
- **#9 — DevTools integrado + CDP opt-in** (`shortcuts.rs`, `browser.rs`, `client.rs`,
  `main.rs`): F12 / Ctrl+Mayús+I alternan DevTools; Ctrl+Mayús+J abre/enfoca; clic derecho →
  «Inspeccionar elemento» (`panel=elements`); `DevToolsClient` y fix `use_default_window` en
  `on_before_dev_tools_popup` (fallo CEF #15); CDP apagado por defecto (`JUPITER_CDP_PORT`
  opt-in). Linux/Xvfb: cerrado 439,5 MiB PSS → abierto 625,4 MiB PSS (7 procs). Capturas
  `despues-devtools.png`, `despues-menu-inspeccionar.png`.
- **#10 — Juegos offline** (`games.rs`, `palette.rs`, `browser.rs`): 2048 y Serpiente en página
  interna (`Ctrl+K` → Juegos), sin red ni procesos extra; Serpiente pausa su temporizador al
  pausar/cambiar/ocultar. Linux/Xvfb: 6 procs; 2048 idle 0,6 % CPU. Capturas
  `despues-juegos-2048.png`, `despues-juegos-serpiente.png`.
- **#11 — Plan de ramas y laboratorio** (`docs/PLAN-RAMAS.md`, MAPA/ESTADO/README).
- **#14 — Plan de ejecución persistente** (`docs/PLAN-EJECUCION.md`): mapa de avances,
  pendientes, worktrees, medición, bitácora y recuperación de contexto.
- **#12 — Memory Saver v3** (`page_state.rs`, `config.rs`, `browser.rs`, `memory.rs`,
  `native_ui.rs`, `settings.rs`): `sleep_never` por sitio (Ajustes con chips/formulario), archivo
  único `paging.bin` gzip (lee formato antiguo), snapshot de formularios/scroll (sin
  `password`/`file`/`hidden`, `JSON.parse` escapado) y botón nativo `◌ N · ~X MB`. Linux/Xvfb:
  3 pestañas 9 procs / 503,7 MiB PSS → 2 dormidas 7 procs / 462,6 MiB (−41,1) y 0,60 % CPU;
  `paging.bin` 277 B/2 registros; formulario y scroll restaurados. Captura
  `despues-memory-saver-v3.png`. Detalle en `docs/BENCHMARK.md`.
- **#13 — Descargas nativas** (`downloads.rs`, `client.rs`, `native_ui.rs`, `palette.rs`,
  `browser.rs`, `state.rs`): `TabDownloadHandler` (`can_download` → 1, `on_before_download`
  guarda en `~/Downloads` / `%USERPROFILE%\Downloads` sin diálogo, `on_download_updated` lleva
  progreso/estado), nombre saneado/único (` (1)`…), permiso `MULTIPLE_DOWNLOADS` aceptado en
  `TabPermissionHandler`; botón nativo `↓ N` (progreso/tooltip) y página `Descargas` con acción
  `Ctrl+K → Descargas`/`Action::Downloads`. Linux/Xvfb: 3 descargas (duplicado + traversal
  saneado), botón, tooltip y página validados con `xdotool`/CDP; sin procesos extra (7 procs,
  466,2 MiB PSS vs 465,8 en nueva pestaña, 0,9 % CPU). Captura `despues-descargas.png`; fallos
  CEF #18 y #19 en README. Detalle en `docs/BENCHMARK.md`.

- **#15 — `EngineBackend` (primer slice)** (`engine.rs`, `browser.rs`, `main.rs`): trait
  neutral sin tipos CEF (`navigate`, `reload`, `go_back`, `go_forward`, `stop`, `focus`,
  `zoom`, `find`, `stop_find`, `execute_script`), `CefBackend` con liberación del Mutex
  antes de tocar CEF, `backend()` global y `next_zoom_level()` puro; migrados navegación,
  recarga, atrás/adelante, foco, zoom, búsqueda y snapshot de Memory Saver. 75 tests (2
  nuevos con `FakeBackend`), release sin warnings, smoke test Xvfb con `xdotool`/CDP
  (navegación, recarga, Ctrl+F, Alt+←/→, zoom). Quedan ciclo de vida/eventos de pestaña,
  DevTools/descargas/inyecciones y backends WebView2/Servo.

- **#16 — Eventos neutrales de `EngineBackend`** (`engine.rs`, `client.rs`, `app.rs`):
  `EngineEvent` sin tipos CEF (`TitleChanged`, `UrlChanged`, `LoadingChanged`,
  `FaviconUrlsChanged`, `FindResult`, `SleepSnapshot`, `MediaPlayingChanged`,
  `CosmeticProbe`, `NewTabRequested`), `EngineEventSink`, `CoreEventSink`,
  `dispatch_event` y `ConsoleSignal::classify_console_message`; callbacks CEF de
  título/URL/carga/favicon/consola/find/popup despachan eventos al núcleo. 77 tests (2
  nuevos), release sin warnings, smoke Xvfb de título/URL/favicon/búsqueda y
  snapshot/media-aware/sesión. Quedan ciclo de vida de pestaña, inyección/DevTools/descargas
  y backends WebView2/Servo.

- **#18 — `normalize_search_engine` en `jupiter-core`**: helper público (usado por
  `valid_engine`/`parse_config` y por Servo S2a) con asserts; 77 tests, release sin warnings.
- **#17 — Crate compartido `jupiter-core`** (`crates/jupiter-core/src/{lib,config,page_state}.rs`,
  `Cargo.toml`, `Cargo.lock`, `src/main.rs`): workspace con `jupiter-core` (`std`+`flate2`,
  sin CEF/UI), `config` y `page_state` movidos íntegros y re-exportados; `jupiter-rs` depende
  por path. **77 tests OK** (66 bin + 11 core), `--locked` OK, release sin warnings nuevos;
  `cargo run` sigue eligiendo el binario raíz. Habilita S2 de Servo y la capa WebView2.

## Validación Windows/Victus (2026-12-21, rama `feat/fase8a-inicio-widgets` sobre `0fec0e4`)
- **Build/tests MSVC**: `scripts\build.cmd test --release --locked` → **77 tests OK** (66 bin +
  11 `jupiter-core`); `build --release --locked` y tests sin warnings (retirado
  `parse_page_text` sin usar de `jupiter-core`). Corregido error de compilación Windows en
  `TabPermissionHandler`: `PermissionRequestTypes::get_raw()` es `i32` en Windows y `u32` en
  Linux; se normaliza con `as u32` (README fallo #20).
- **Medición en reposo** (ventana real 1280×860 @125 %, release, `LOCALAPPDATA` temporal
  aislado, CDP apagado, 15 s tras 20 s de arranque): **5 procesos / 307 MiB WS / 198 MiB
  privada / 0,14 % total (0,02 de un núcleo)**; sin regresión frente a 320/217 de #7 (mismos
  5 procesos, widgets en el renderer existente).
- **En vivo**: reloj (clic → segundos), Pomodoro (modos, iniciar/pausar/reanudar, fin forzado
  de Descanso/Enfoque con sesiones y campana), sonidos Web Audio (`AudioContext` en `running`,
  4 sonidos, volumen 55→80 %, detener y parada al ocultar pestaña con `Ctrl+T`), accesos (clic
  GitHub carga la web), fondos océano/atardecer/OLED/aurora persistidos, Ajustes/Apariencia
  con acento azul/esmeralda/fondo/Mica/reset, y teclado real `Ctrl+,`/`Ctrl+T`/`Ctrl+W`.
- **Mica**: DWM acepta attr 38 (2 con Mica ↔ 1 sin Mica), 20=1 y 33=2; 34–36/1029 devuelven
  `0x80070057` en Win11 26H2 build 26300 y se ignoran; capturas de ventana on/off idénticas
  (0 píxeles de diff) porque CEF Views pinta fondo opaco → se queda experimental, apagado por
  defecto y sin promocionar. Capturas `despues-inicio-widgets-windows.png`,
  `despues-inicio-acento-windows.png` y `despues-ajustes-apariencia-windows.png`.
- **Completado el 2026-12-21 (rama `feat/validacion-windows-gabriel-windows` sobre `1ce3301`)**
  - **DevTools/inspección**: `F12`/`Ctrl+Mayús+I` abren/cierran desde página y desde la ventana
    DevTools; `Ctrl+Mayús+J` no anida; clic derecho → `End`+`Enter` abre con `panel=elements`.
    Medido 5/319 WS → 6/589 WS abierto → 5/389 WS tras cerrar; captura
    `despues-devtools-windows.png`.
  - **Memory Saver v3**: `sleep_never=localhost` mantuvo la pestaña; 3 despiertas 7 procs/411
    WS/225 priv → 2 dormidas 5/324/209 (−87 WS, −16 priv, 0 CPU); `paging.bin` 262 B/2
    registros; snapshot con Ada Lovelace/hola mundo/azul/checkbox/radio/scroll 900 sin
    password/hidden y restauración correcta al despertar; indicador `◌ 2 · ~33 MB`.
    Captura `despues-memory-saver-v3-windows.png`.
  - **Descargas nativas**: `%USERPROFILE%\Downloads` temporal; `informe final.txt` +
    `informe final (1).txt` (20 B, `MULTIPLE_DOWNLOADS`), `_.._evil.txt` (4 B dentro de
    Downloads) y `_CON.txt` (9 B) saneados; `lento.bin`/`lento (1).bin` 320 KB cada uno con
    indicador `↓ 6 · 40%`; tooltip y layout 125 % validados; clic abre `Descargas` con 6
    registros `Completada`; `Ctrl+K → Descargas` OK. Capturas `despues-descargas-windows.png` y
    `despues-descargas-pagina-windows.png`.
  - **EngineBackend smoke**: `Ctrl+L` navegación y título/URL, `F5` reload, `Alt+←/→` historial
    propio, `Ctrl++`/`Ctrl+0` zoom (dpr 1,25→1,369→1,25), `Ctrl+F` find `1 / 1` + Esc,
    `execute_script` vía snapshot MSv3, `window.open` → `NewTabRequested` pestaña nueva. Sin
    cambios de código ni procesos extra.
  - **Pendiente de código abierto**: resto de carriles (ciclo de vida de pestaña/inyecciones/
    descargas/ventana en `EngineBackend`, Servo S2b, WebView2, clima/perfil/updater/Doom,
    H.264/AAC).
  - **Núcleo compartido**: `src/memory.rs` movido a `crates/jupiter-core/src/memory.rs`
    (PR #32 mergeado, `0e3d54f`, `c0490bf`; 84 tests = 41 bin + 43 core, sin warnings); `downloads.rs`
    movido a `crates/jupiter-core/src/downloads.rs` (PR #34 mergeado, `c53c3f4`, `a71a01e`; 85 tests = 38 bin +
    47 core, sin warnings); `newtab.rs` movido a `crates/jupiter-core/src/newtab.rs` (PR #36
    mergeado, `c1f5ad0`, `4b2b040`; 86 tests = 34 bin + 52 core, sin warnings); `settings.rs`
    movido a `crates/jupiter-core/src/settings.rs` (PR #38 mergeado, `126b993`, `d67c2e5`; 87 tests = 30 bin +
    57 core, sin warnings); `autocomplete.rs` movido a `crates/jupiter-core/src/autocomplete.rs`
    (PR #40 mergeado, `2e191ea`, `13e4907`, 2026-12-21; 87 tests = 25 bin + 62 core, sin warnings);
    `shields_page.rs` movido a `crates/jupiter-core/src/shields_page.rs` (PR #42 mergeado, rama
    `feat/core-shields-page-gabriel-windows`, `1437dc0`, `a22eb35`; 88 tests = 22 bin + 66 core,
    sin warnings); `favicon.rs` movido a `crates/jupiter-core/src/favicon.rs` (PR #44, rama
    `feat/core-favicon-gabriel-windows`, `9901b1c`, `549ddee`, 2026-12-21; 88 tests = 18 bin + 70 core, sin
    warnings; `image` en core y binario solo con `cef` + `jupiter-core`).

## Ramas y laboratorio
- Detalle vivo en [`docs/PLAN-EJECUCION.md`](PLAN-EJECUCION.md):
  - `feat/core-normalize-engine-gabriel-linux`: ✅ PR #18 (`e02722b`).
  - `feat/core-paginas-compartidas-gabriel-windows`: ✅ PR #22 (`bf3dc00`; 82 tests, tema/
    historial/marcadores/html en `jupiter-core`).
  - `feat/core-shields-gabriel-windows`: ✅ PR #24 (`94e59cf`; Escudos + filtros en
    `jupiter-core`, 49 bin + 33 core).
  - `feat/core-games-gabriel-windows`: ✅ PR #26 mergeado (`54725c1`; Juegos en
    `jupiter-core`, 83 tests = 47 bin + 36 core).
  - `feat/core-palette-gabriel-windows`: ✅ PR #28 mergeado (`61a208e`, 2026-12-21; Paleta en
    `jupiter-core`, 84 tests = 44 bin + 40 core).
  - `feat/engine-devtools-gabriel-windows`: ✅ PR #30 mergeado (`c9032bf`, 2026-12-21; DevTools/
    inspección en `EngineBackend`, 84 tests = 44 bin + 40 core).
  - `feat/core-memory-gabriel-windows`: ✅ PR #32 mergeado (`0e3d54f`, `c0490bf`, 2026-12-21;
    Memoria en `jupiter-core`, 84 tests = 41 bin + 43 core).
  - `feat/core-downloads-gabriel-windows`: ✅ PR #34 mergeado (`c53c3f4`, `a71a01e`, 2026-12-21; Descargas
    en `jupiter-core`, 85 tests = 38 bin + 47 core).
  - `feat/core-newtab-gabriel-windows`: 🔄 PR #36 mergeado (`c1f5ad0`, `4b2b040`, 2026-12-21; Nueva pestaña
    en `jupiter-core`, 86 tests = 34 bin + 52 core).
  - `feat/core-settings-gabriel-windows`: 🔄 PR #38 mergeado (`126b993`, `d67c2e5`, 2026-12-21; Ajustes
    en `jupiter-core`, 87 tests = 30 bin + 57 core).
  - `feat/core-autocomplete-gabriel-windows`: ✅ PR #40 mergeado (`2e191ea`, `13e4907`, 2026-12-21; Autocompletado
    en `jupiter-core`, 87 tests = 25 bin + 62 core).
  - `feat/core-shields-page-gabriel-windows`: ✅ PR #42 mergeado (`1437dc0`, `a22eb35`, 2026-12-21; Página de Escudos
    en `jupiter-core`, 88 tests = 22 bin + 66 core).
  - `feat/core-favicon-gabriel-windows`: 🔄 PR #44 mergeado (`9901b1c`, `549ddee`, 2026-12-21; Favicons
    en `jupiter-core`, 88 tests = 18 bin + 70 core).
  - `feat/engine-load-hooks-gabriel-windows`: 🔄 PR #46 mergeado (`2cb67c2`, `8d76fd8`, 2026-12-21;
    `inject_shields`/`restore_snapshot` en `EngineBackend` y `TabLoadHandler` migrado, 88 tests =
    18 bin + 70 core; sin merge).
  - `feat/engine-downloads-gabriel-windows`: 🔄 PR #48 mergeado (`6c9c3d0`, `4abd391`, 2026-12-21;
    `begin_download`/`update_download`/`allow_permission` en `EngineBackend`, handlers de
    descargas y permisos migrados, 88 tests = 18 bin + 70 core; sin merge).
  - `feat/core-shortcuts-youtube-gabriel-windows`: 🔄 PR #50 mergeado (`15b951c`, `6d66cc7`, 2026-12-21;
    `youtube.rs` y la parte pura de `shortcuts.rs` en `jupiter-core`, fachada CEF con
    `handle`/`run`, 88 tests = 18 bin + 70 core; sin merge).
  - `feat/core-compartido-gabriel-linux`: ✅ PR #17 (`9da5f15`).
  - `feat/engine-backend-gabriel-linux`: ✅ PR #15 (`b0a6801`; 75 tests).
  - `feat/engine-events-gabriel-linux`: ✅ PR #16 (`54a274a`; 77 tests).
  - `experiments/servo-shell` (`1558324` en origin, **sin merge**): **S0–S5 completados**.
    S0 `34d5fd0`; S1 `c7d0f06`; build limpio `ff4152f`/`7b82022` (clang 18 25:13, MOZJS
    source clang-19 46:42); S2a `0aab5f1`; S2b `4bd3920`; S2c `965e3e2` (Memory Saver
    `page_state`, Escudos reales, paleta); S3 `7f4e9a9` (matriz 15 escenarios reales, 15/15
    salidas 0); S4a `45451ab` (`media-gstreamer`, playback local OK); S4b/S2d `e5457ce`
    (WebGL1/2 llvmpipe, WebGPU adapter/device Intel HD 520, audio aislado PipeWire sink
    nulo, historial propio 14/14, H.264 progresivo remoto OK, YouTube sin `MediaSource`/MSE);
    **S5 `1558324`**: evaluación/puerta → **se queda en laboratorio, no promocionar** (no
    cumple ≥30 % recursos con paridad + CPU/1080p no peor + matriz; faltan MSE/YouTube, APIs
    web, VA-API, audio audible real, chrome/popups, descargas sin API y DRM). `s5/REPORT.md`;
    worktree `/tmp/opencode/wt-servo2` con target (~6,9 GiB).
  - `experiments/webview2-windows`: ✅ **PoC medida** (`c8e0f45`, sin merge): 409 KB + runtime
    Edge 159; nueva pestaña 7/327 WS vs CEF 5/307; 4K60 AV1 8/1103/844/0,42 núcleo vs CEF
    7/1289/1147/0,24; H.264/AAC + AV1/VP9 HW; **no promocionada** (falla puerta). Próximo si
    se decide: `EngineBackend`/flags/matriz o modo ligero Windows.
  - `experiments/cef-flags-gabriel-linux` (`9cc7431` en origin, sin merge): benchmark de
    flags CEF A/B/C vs baseline; ninguno se promociona (`src/app.rs` intacto).
- **Servo** sigue activo (v0.9.0 dic-2026); Verso archivado; SpiderMonkey C++; política
  upstream “No AI” (usar como dependencia, no enviar parches de IA).
- `experiments/egui-shell` (antigua): spike OSR descartado por RAM/CPU en 4K.
- Ramas `feat/...` de #8–#18 ya mergeadas; se pueden borrar en remoto cuando se quiera.
- **Toolchain y build limpio Servo**: instalados `clang` 18 + `clang-19`, `libclang-dev`,
  `libclang-19-dev`, `llvm-19-dev` y cabeceras `-dev`. Validado en `clean-build/`
  (`ff4152f`, `7b82022`): normal clang 18 **25:13** pared, binario 152,37 MiB, smoke local
  OK; `MOZJS_FROM_SOURCE=1` clang-19 **46:42** pared, binario 151,41 MiB, SpiderMonkey real
  (`libjs_static.a`), smoke 3/3 OK; workarounds de fontconfig/libz-sys retirados (solo
  `PKG_CONFIG=/usr/bin/pkg-config`). Worktree `wt-servo-clean` eliminado.

## Siguiente bloque propuesto
1. **Servo congelado en laboratorio** (`experiments/servo-shell` `1558324`, S5
   [`s5/REPORT.md`]: **no promocionar**). Revisar releases mensuales de Servo y reabrir solo
   si aparecen MSE/`MediaSource`/MediaCapabilities, APIs web faltantes, VA-API/medios o un
   cambio que justifique repetir la matriz y el benchmark 1:1. **S4b/S2d y S5 ya hechos**:
   WebGL1/2 reales con llvmpipe, WebGPU adapter/device Intel HD 520, audio aislado PipeWire
   sink nulo, historial propio 14/14; YouTube bloqueado por ausencia de MSE; **no promocionar**.
2. **Validar en Windows/Victus** (`gabriel-windows`): ✅ **carril 0 cerrado** el 2026-12-21
   (build/tests 77, workspace `jupiter-core`, widgets/audio/Mica, DevTools, MSv3, descargas,
   Juegos y `EngineBackend`); ✅ **PoC WebView2 medida** (`experiments/webview2-windows`
   `c8e0f45`, no promocionada). Próximo si se retoma: integrar/tunear WebView2 o Port
   `EngineBackend`/Servo S2b.
3. **Main CEF**: completar la capa de motor agnóstica (ciclo de vida de vista/pestaña y
   ventana/sesión; inyección/snapshot en PR #46, descargas/permisos en PR #48 y
   DevTools/inspección en PR #30 ya hechos),
   benchmark reproducible y ajustes de procesos/GPU medidos.
   **WebView2** ya tiene PoC medida (`experiments/webview2-windows`, no promovida; opcional:
   integrarla en `EngineBackend`, tuning de flags y matriz amplia).
4. Fase 8 restante: updater/instaladores, Doom offline y decisión H.264/AAC (clima,
   perfil/portable, icono, logo e instancia única/URLs ya integrados).

## Bloques anteriores (ya en `master`)
- **Fase 8a-1 — paleta `Ctrl+K`** (PR #7): página con pestañas/acciones/marcadores/historial,
  filtro sin acentos, teclado y Abrir URL/Buscar; 54 tests; capturas `despues-paleta-*.png`.
- **Arranque dormido + favicons** (PR #6): pestañas de fondo nacen dormidas; favicons 16/32 px;
  4 pestañas 8/477 MiB → 5/278 MiB.
- **Fase 7b** (PR #5): cosméticos, scriptlets y avisos de cookies; 45 tests.
- **Fase 7a** (PR #4): Escudos por sitio, allowlist, stats por tipo y página de Escudos; 43 tests.
- **Rediseño visual CEF Views**: barra nativa oscura, DWM Win11 y páginas internas con
  `page_theme.rs`.
- **Memory Saver v2 / Fase 6** (PR #2): audio-aware, LRU, gzip, autocompletado, Ctrl+F,
  ajustes; 37 tests.
- **Spike egui + CEF OSR** descartado: 334 MiB vs 293 en reposo; 0,84 vs 0,24 núcleo en 4K.

## Cómo retomar en una sesión nueva (pegar esto tal cual)
> Estoy en el repositorio `jupiter-rs` (rama `master`). Cuenta GitHub:
> `gabrielmolletones19-star`. Lee `docs/PLAN-EJECUCION.md`, `docs/ESTADO.md`, `docs/PLAN-RAMAS.md`,
> `CONTRIBUTING.md`, `docs/MAPA.md`, `docs/BENCHMARK.md`, `git status`, `git worktree list` y
> `git log -5`. El carril 0 de validación Windows de `master` (#8–#18) quedó cerrado el
> 2026-12-21 y la PoC WebView2 está medida en `experiments/webview2-windows` (`c8e0f45`, sin
> merge, no promovida); el núcleo compartido incluye tema, historial, marcadores, Escudos,
> juegos, paleta, Memoria, Descargas, Nueva pestaña, Ajustes, Autocompletado, página de
> Escudos, Favicons, YouTube y la lógica pura de atajos, inyección/snapshot, descargas/permisos
> ciclo de vida de vistas, ventana/sesión y cargas internas en `EngineBackend`, barra nativa renovada, caché de nueva pestaña, clima opcional en el inicio, icono/manifest SegmentHeap, logo visible en ventana/barra, perfil aislado/portable, instancia única/URLs, ventana redimensionable/minimizable, tema personalizado `theme.conf`, botones diferidos/título sin texto, reabrir pestaña cerrada, empaquetado portable/instalador y página de Actualizaciones, importar marcadores HTML, bóveda local de contraseñas cifrada, perfiles múltiples, autollenado/guardado de contraseñas y aplicador nativo de actualizaciones (PR #22/#24/#26/#28/#30/#32/#34/#36/#38/#40/#42/#44/#46/#48/#50/#52/#53/#54/#55/#56/#57/#58/#59/#60/#61/#62/#63/#64/#65/#66/#67/#68/#69/#71/#72/#73/#74/#75 y docs #70 mergeados; **128 tests = 13 bin + 115 core** en `master`). Sigue con la capa de motor
> agnóstica: reutilizar todo el núcleo en Servo S2b y los backends WebView2/Servo (ciclo de vida de vista/pestaña, ventana/sesión, cargas internas, inyección/snapshot, descargas/permisos y DevTools ya hechos), más rendimiento real y producto restante (aplicador nativo de actualizaciones, instalador compilado con ISCC, Doom, H.264-AAC; ideas de ytm-rs en `docs/REFERENCIA-YTM-RS.md`: presets JSON, i18n, socket Unix, CI clippy), y actualiza
> `docs/PLAN-EJECUCION.md` al cerrar cada bloque.
