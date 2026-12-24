# Jupiter Rust

[![CI](https://github.com/gabrielmolletones19-star/jupiter-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/gabrielmolletones19-star/jupiter-rs/actions/workflows/ci.yml)
[![License: Attribution required](https://img.shields.io/badge/License-Attribution%20required-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/gabrielmolletones19-star/jupiter-rs)](https://github.com/gabrielmolletones19-star/jupiter-rs/releases)

> **Beta experimental temprana · v0.2.3** — proyecto personal en desarrollo activo.
> **Interfaz nativa en Rust sobre CEF/Chromium (C++)**: no es un motor web propio ni 100 % Rust;
> el shell y la UI están en Rust, el renderizado web es Chromium. No lo uses aún como tu único
> navegador: Windows va sin firma (SmartScreen avisa), la bóveda de contraseñas es experimental
> (prueba con credenciales falsas) y faltan H.264/AAC/DRM, extensiones y arrastrar pestañas.
>
> [Descargar v0.2.3](#descargas-beta) · [Cómo probar y reportar](docs/TESTING.md) ·
> [Discussions](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions) ·
> [Issues](https://github.com/gabrielmolletones19-star/jupiter-rs/issues) ·
> [Ayudar](#quieres-ayudar)

Novedades por versión: [`CHANGELOG.md`](CHANGELOG.md). **Autor:**
[Gabriel Molletones](https://github.com/gabrielmolletones19-star)
([@gabrielmolletones19-star](https://github.com/gabrielmolletones19-star)) — ver
[`AUTHORS.md`](AUTHORS.md) y [`CITATION.cff`](CITATION.cff) para citar o dar crédito.

Jupiter Rust es un navegador de escritorio para **Windows y Linux** con **interfaz nativa en
Rust** (widgets CEF Views) sobre el motor **CEF/Chromium**: sin React, sin Electron, sin Node en
la barra, sin servidor HTTP local y sin capa IPC para la UI. La identidad visual es sobria y
cálida (tema **Tierra** con acento **Óxido** por defecto, superficies planas y sin brillos).
Objetivo: buen rendimiento (RAM/CPU/GPU), adblock (incluido YouTube) e i18n es/en/ru.

## Descargas (beta)

| Plataforma | Archivo | Tamaño | Notas |
|---|---|---:|---|
| **Windows 10/11 x64** | [`JupiterRust-setup-0.2.3.exe`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/JupiterRust-setup-0.2.3.exe) | 144,7 MB | Instalador Inno Setup; **sin firma** (SmartScreen) |
| **Windows portable** | [`JupiterRust-0.2.3-portable.zip`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/JupiterRust-0.2.3-portable.zip) | 199,0 MB | Descomprimir y ejecutar; datos en `data\` |
| **Linux x64 portable** | [`JupiterRust-0.2.3-linux-x64.tar.gz`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/JupiterRust-0.2.3-linux-x64.tar.gz) | 388,0 MB | Portable con runtime CEF; `./jupiter-rs.sh` |
| **Linux x64 .deb** | [`JupiterRust-0.2.3-linux-x64.deb`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/JupiterRust-0.2.3-linux-x64.deb) | 271,3 MB | Instalador Debian/Ubuntu con `.desktop` e icono |

Todo está en la **[release v0.2.3](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3)**.
Verifica los archivos con
[`SHA256SUMS.txt`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/SHA256SUMS.txt)
(Windows) o
[`SHA256SUMS-linux.txt`](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/download/v0.2.3/SHA256SUMS-linux.txt)
(Linux). En Windows, SmartScreen: **Más información → Ejecutar de todas formas** solo tras
verificar el hash (la firma de código sigue pendiente, issue
[#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105)).

**Estado**: beta experimental (v0.2.3). 185 tests, CI Windows MSVC + Linux (tests, build y
`clippy -D warnings`), releases automáticas con artefactos Windows y Linux. Lo que funciona y lo
que falta está en [`CHANGELOG.md`](CHANGELOG.md), [`docs/MAPA.md`](docs/MAPA.md) y
[`docs/CODECS.md`](docs/CODECS.md). Para probar y reportar, sigue
[`docs/TESTING.md`](docs/TESTING.md).

**Cómo se hizo**: proyecto personal desarrollado en gran parte con asistencia intensiva de IA,
con revisión humana, pruebas (`185 tests`), `clippy -D warnings`, CI Windows/Linux y mediciones
propias. Las decisiones de producto, la validación de las releases y la responsabilidad sobre
el código son del autor.

## Capturas

| Inicio (Windows, tema Tierra · Óxido) | Inicio (Linux x64, CEF real) |
|---|---|
| <img src="docs/capturas/nuevo-inicio-rustico-windows.png" alt="Nueva pestaña con widgets, tema Tierra y acento Óxido" width="420"> | <img src="docs/capturas/despues-inicio-widgets-linux.png" alt="Nueva pestaña en Linux x64 con tema Tierra y acento Óxido" width="420"> |
| **Ajustes: Apariencia y temas (Windows)** | **Ajustes: Apariencia y temas (Linux x64, CEF real)** |
| <img src="docs/capturas/nuevo-ajustes-apariencia-rustico-windows.png" alt="Ajustes: Apariencia con temas y acento Óxido" width="420"> | <img src="docs/capturas/despues-temas-miniaturas-linux.png" alt="Ajustes: Apariencia con miniaturas de temas en Linux" width="420"> |

Capturas en inglés del mismo diseño:
[inicio](docs/capturas/despues-inicio-widgets-linux-en.png) y
[Ajustes/Temas](docs/capturas/despues-temas-miniaturas-linux-en.png). Más capturas de bloques
anteriores están en [`docs/capturas/`](docs/capturas) y en
[`docs/BENCHMARK.md`](docs/BENCHMARK.md).

## ¿Quieres ayudar?

- **Probar**: sigue la [guía de pruebas beta](docs/TESTING.md) (10–15 min) y cuéntanos tu
  experiencia en [Discussions](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions)
  o abre un [issue](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/new/choose).
  Necesitamos sobre todo testers en Windows 10/11 y Linux X11/Wayland.
- **Contribuir**: busca etiquetas `good first issue` / `help wanted`: empaquetado Linux
  (`.deb`/AppImage/`.desktop`), Wayland/VA-API, accesibilidad
  ([#109](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/109)), arrastrar
  pestañas ([#108](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/108)), tests,
  i18n y documentación. Empieza por [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Difundir**: comparte la release con quien pueda probarla; los límites están avisados arriba.

## Qué hace hoy

- **Interfaz nativa 100 % Rust** (`src/native_ui.rs`): barra de pestañas, botones atrás/adelante/recargar,
  campo de direcciones nativo (Enter navega o busca con el buscador configurado), Escudos,
  Memory Saver y ajustes. Barra nativa sobria y plana con orbe de Jupiter, pestaña activa
  tintada con el acento configurado, botones de navegación y chips de Escudos/Memory/Descargas
  (`src/win_chrome.rs` para caption/borde Win11). Cada clic llama directo a las funciones de
  `browser.rs`; no hay renderer para la UI.
- **Pestañas**: crear (+), cambiar y cerrar (×); cada pestaña es un `BrowserView` (proceso renderer
  propio). Popups y `target="_blank"` abren pestaña nueva; cerrar la última abre una nueva.
- **Icono y binario Windows** (`build.rs`, `winresource`, `assets/icon.ico`): icono propio de
  Júpiter (planeta 3D con bandas y anillo, diseñado con Sculta), metadatos `ProductName`/
  `FileDescription` = `Jupiter Rust`, manifest con **`SegmentHeap`** (Windows devuelve antes la
  RAM tras picos; también aplica a los procesos hijo de CEF) y modo GUI sin consola
  (`windows_subsystem = "windows"`). Medición y notas de diseño/empaquetado en
  `docs/REFERENCIA-YTM-RS.md` y `docs/BENCHMARK.md`. El logo 3D se pinta además en la barra
  de pestañas (botón de nueva pestaña, bitmap 32×32 embebido) y como icono de la ventana
  (`Window::set_window_icon` con 32/64 px y `WM_SETICON` con el icono del exe en Windows).
- **Perfil aislado y modo portable** (`src/main.rs`, `crates/jupiter-core/src/config.rs`): el
  perfil CEF (cookies, caché, `localStorage`) vive en `%LOCALAPPDATA%\JupiterRust\cef`
  (`cache_path`/`root_cache_path`, `persist_session_cookies=1`), separado del `CEF\User Data`
  global; si hay un `portable.txt` junto al ejecutable, todos los datos (config, sesión,
  paginación, historial, marcadores, Escudos y perfil CEF) van a `<carpeta del exe>\data`.
  Con **perfiles** (`profiles.txt`), la carpeta de datos pasa a ser la del perfil activo:
  `Principal` usa la carpeta base y los demás `<base>/profiles/<id>` (ver el apartado de perfiles).
- **Instancia única y URLs por línea de comandos** (`src/single_instance.rs`): si ya hay un
  Jupiter abierto con el mismo perfil, un segundo `jupiter-rs [url...]` le pasa las URLs por
  named pipe en Windows (`\\.\pipe\jupiter-rs-<hash>`) o por **socket Unix en Linux/macOS**
  (`jupiter-rs-<hash>.sock` en `$XDG_RUNTIME_DIR` o el temporal, permisos `0600`; PR #83), las
  abre en pestañas nuevas y trae la ventana al frente; el segundo proceso sale. El nombre del
  pipe/socket depende de `data_dir()`, así que el portable y el instalado pueden convivir; un
  socket huérfano de un cierre anterior se elimina al arrancar y en el primer arranque también
  se abren las URLs de `argv`.
- **Temas predefinidos embebidos** (`crates/jupiter-core/assets/themes/presets.json`,
  `page_theme.rs`, `settings.rs`): 10 presets propios (obsidiana, noche-oled, tierra, océano,
  bosque, rosa-cuarzo, ámbar-nocturno, pergamino, azul-hielo, solarizado) con JSON embebido y
  validado una sola vez (sin red/FS). Ajustes muestra tarjeta «Temas predefinidos» con
  **miniaturas ricas de ventana/página** dibujadas solo con CSS (barra, líneas, pastilla y
  acentos del preset, sin imágenes ni bytes extra); se persiste `theme_preset=<id>` en
  `config.txt`. Precedencia: `theme.conf` > preset > `accent`/`page_theme` base; los presets
  claros/oscuros afectan páginas internas, `color-scheme` y barra nativa (`ui_accent`).
  Presets en PR #76 y miniaturas ricas en PR #117.
- **Tema personalizado (`theme.conf`)**: archivo opcional en la carpeta de datos
  (`%LOCALAPPDATA%\JupiterRust\theme.conf` o `<exe>\data\theme.conf`) con líneas
  `accent=#RRGGBB`, `accent_2`, `accent_text` y `bg`; sobrescribe los colores de las páginas
  internas y de la barra nativa (si solo se define `accent`, los tonos secundario y de texto
  se derivan de él). Ajustes muestra una nota cuando `theme.conf` está activo.
- **Atajos de teclado** (`src/shortcuts.rs`, fachada CEF; `Command` y `command_for` puros en `crates/jupiter-core/src/shortcuts.rs`): Ctrl+T nueva pestaña, **Ctrl+Mayús+N nueva pestaña privada (incógnito)**, Ctrl+Mayús+T reabrir la última pestaña web cerrada (pila de hasta 16 en memoria; las páginas internas no se apilan), Ctrl+W cerrar, Ctrl+L foco en la
  barra de direcciones (Escape restaura la URL y Enter devuelve el foco a la página), Ctrl+R / F5
  recargar, Ctrl+Tab / Ctrl+Mayús+Tab (y Ctrl+Pág.Arriba/Abajo) cambiar de pestaña,
  **Ctrl+Mayús+Pág.Arriba/Abajo mover la pestaña activa a izquierda/derecha** (PR #81; también
  comandos «Mover pestaña a la izquierda/derecha» en la paleta; el orden se guarda en
  `session.txt`), Alt+←/→
  atrás/adelante, Ctrl+H historial, Ctrl+D marcador, Ctrl+Mayús+O página de marcadores,
  Ctrl+Mayús+B mostrar/ocultar la barra de marcadores, Ctrl+K paleta de comandos, Ctrl+F buscar
  en la página, Ctrl+, ajustes, Ctrl+= / Ctrl+- / Ctrl+0 zoom, F11 pantalla completa y
  F12 / Ctrl+Mayús+I (DevTools) / Ctrl+Mayús+J (abrir/enfocar DevTools). Se capturan antes del
  renderer (`on_pre_key_event`) para que funcionen aunque el foco esté en un campo de texto.
- **Autocompletado de la barra** (`crates/jupiter-core/src/autocomplete.rs`, reexportado como `crate::autocomplete`, + panel nativo en `src/native_ui.rs`): sugiere marcadores (★,
  con prioridad) e historial mientras escribes; flechas arriba/abajo para elegir, Enter o clic
  acepta y Escape cierra. También navega directamente si escribes una URL o buscas con el
  buscador configurado (Google, DuckDuckGo o Bing).
- **Búsqueda en página** (Ctrl+F): barra nativa con contador `n / total`, botones anterior,
  siguiente y cerrar; Enter / Mayús+Enter para saltar coincidencias y Escape para cerrar.
- **DevTools integrado (consola e inspector)** (`src/browser.rs`, `src/client.rs`,
  `src/shortcuts.rs`): `F12` o `Ctrl+Mayús+I` abren/cierran la ventana propia de DevTools de la
  pestaña activa; `Ctrl+Mayús+J` la abre/enfoca (la pestaña **Console** está dentro de DevTools).
  Clic derecho en la página → **Inspeccionar elemento** abre DevTools en el punto pulsado
  (`panel=elements`). Con el foco en DevTools, `F12`/`Ctrl+Mayús+I` la cierran sin anidar otra
  ventana; añade un renderer extra solo mientras está abierta. CEF/DevTools exige cliente no nulo
  y `on_before_dev_tools_popup` → `use_default_window = true` (ver fallo CEF #15).
  La apertura/cierre e inspección pasan por `EngineBackend` (`show_dev_tools`/`toggle_dev_tools`,
  operaciones neutrales sin tipos CEF en `src/engine.rs`); `browser.rs`/`client.rs` resuelven el
  `tab_id` y delegan en el backend. La inyección de Escudos (`inject_shields`), el ayudante de
  login para contraseñas (`inject_password_helper`, solo con la bóveda desbloqueada) y la
  restauración de snapshot de Memory Saver (`restore_snapshot`) también pasan por `EngineBackend`:
  `TabLoadHandler` solo filtra el frame principal y delega en el backend (`on_load_start`:
  Escudos; `on_load_end`: snapshot, después Escudos y después el ayudante de contraseñas). El ciclo de vida de la vista también
  está en el trait neutral: `attach_view` (crear/adjuntar oculta), `show_view` (mostrar una y
  ocultar el resto), `detach_view` (soltar vista y cerrar navegador al dormir o cerrar) y
  `close_all_views` (cierre al salir). El ciclo de ventana también: `create_main_window`
  (ventana principal + UI nativa + restauración de sesión), `set_window_title` y `quit`
  (salir del bucle de mensajes). Las navegaciones internas de paleta/Ajustes/Escudos/nueva
  pestaña interceptadas en `on_before_browse` también llaman a `navigate` (sin `frame.load_url`
  directo en `client.rs`).
- **Ajustes** (Ctrl+, o el engranaje de la barra, `crates/jupiter-core/src/settings.rs`,
  fachada CEF en `src/settings.rs`): página interna con Memory
  Saver (activar, tiempo de inactividad, umbral de RAM libre y **sitios que nunca se duermen**
  `sleep_never` con chips/formulario), buscador, barra de marcadores,
  **Apariencia** (acento de la interfaz entre violeta, azul, esmeralda, ámbar y rosa; fondo de
  páginas internas aurora, negro OLED, océano o atardecer; y Mica experimental en Windows 11),
  Escudos, **Clima opcional** (activar el widget del inicio y guardar la ciudad; usa
  Open-Meteo solo si está activado), restablecer valores, **Exportar ajustes** / **Importar
  ajustes** (PR #85: diálogos nativos Guardar/Abrir; `write_export_file`/`read_import_file`/
  `parse_import_text` validan `config.txt` ≤32 KB con líneas `clave=valor` y al menos una clave
  conocida; al importar se aplica, se guarda y se recarga Ajustes con aviso) y enlaces
  **Privacidad**, **Contraseñas**, **Perfiles** y **Actualizaciones** en el pie. Los enlaces
  internos (`https://jupiter.invalid/set?...`) se interceptan en Rust, guardan `config.txt` y
  recargan la página al instante. El render es puro
  en el núcleo (`render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`); la fachada CEF
  inyecta la configuración activa y la marca `Rust · CEF`, y `handle_action` aplica `apply_query_to`
  al estado/escudos y a `config.txt`. **Solo HTTPS (HTTPS-only, PR #86, opt-in)**: toggle en la
  tarjeta Escudos (`https_only=1/0` en `config.txt` y en la página) que reescribe las
  navegaciones `http://` de hosts públicos a `https://` (tanto en clics como en `navigate`),
  respetando `localhost`, `*.localhost`, `*.local`, loopback/IP privada/enlace local y
  `0.0.0.0`.
- **Actualizaciones** (`crates/jupiter-core/src/update.rs`, fachada CEF en `src/update.rs`):
  página interna (**Ctrl+K → Actualizaciones**, enlace en el pie de Ajustes o
  `https://jupiter.invalid/update`) con la versión del binario (`env!("CARGO_PKG_VERSION")`).
  Al abrirse (o al pulsar **Volver a comprobar**) consulta la API pública de GitHub Releases
  del repo, compara la etiqueta con la versión instalada (semver con pre-releases) y:
  si hay una versión nueva muestra nombre, notas, tamaño y **digest SHA-256** (si el asset lo
  trae) con botón/enlace de descarga del instalador o portable (lo baja el gestor nativo);
  si estás al día o el repo aún no tiene releases publicadas (404) lo dice con enlace a
  GitHub; si falla la red, aviso y enlace alternativo. No consulta nada hasta abrirse y no
  envía datos del usuario. El manifest Windows declara **PerMonitorV2** explícitamente.
  **Aplicador nativo** (PR #75): el botón **Instalar automáticamente** (`INSTALL_URL` →
  `https://jupiter.invalid/update/install`) lanza en un hilo `update::download_latest` (consulta
  la API con `ureq` + `serde_json`, valida semver, elige instalador/portable, descarga por
  streaming en `<datos>/updates/` con límite de 400 MB y calcula SHA-256 con `ring`, comparándolo
  con el `digest` `sha256:` que publica GitHub; si no coincide borra el archivo y avisa). Con
  instalador (`.exe`, o `.cmd/.bat/.ps1/.sh` para pruebas) lanza
  `jupiter-rs.exe --apply-update <ruta> --after=<pid>`, que en `main.rs` se atiende antes de
  inicializar CEF: espera a que termine Jupiter (Win32 `OpenProcess`/`WaitForSingleObject`; `/proc`
  en Linux), ejecuta el instalador con `/SILENT /NORESTART` (o `cmd /C`/`sh` según extensión) y
  registra el resultado en `updates/apply.log`; la ventana actual se cierra con una tarea del
  hilo UI. Con `.zip` portable solo lo descarga y verifica, mostrando la ruta. La página muestra
  «Descargando actualización…» (spinner) y luego el resultado o el error. `JUPITER_UPDATE_API`
  permite apuntar a una API local en desarrollo/smoke (acepta assets en `127.0.0.1`/`localhost`).
  **Publicar release**: `scripts/release-windows.ps1 -Tag vX.Y.Z -Notes "..." [-Draft]
  [-Prerelease] [-DryRun]` empaqueta (portable `.zip` + instalador `.exe` si hay Inno Setup),
  comprueba `gh` y ejecuta `gh release create` subiendo los assets (GitHub calcula el digest
  SHA-256 que usa el aplicador). **Inno Setup 6.7.3** instalado vía winget
  (`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`); primera release **v0.1.0** publicada el
  2026-12-22 con `JupiterRust-setup-0.1.0.exe` (137,2 MB, digest
  `sha256:bad94eaf…`) y `JupiterRust-0.1.0-portable.zip` (188,6 MB, digest `sha256:a03a8907…`).
  Falta firmar el código (certificado) para SmartScreen.
- **Página de inicio con widgets** (`crates/jupiter-core/src/newtab.rs`, fachada CEF en
  `src/newtab.rs`, HTML autocontenido sin red ni servidor):
  buscador con el motor configurado, 6 accesos rápidos, **reloj** (minutos alineados al minuto;
  clic para mostrar segundos), **Pomodoro** (enfoque 25 / descanso 5 / largo 15 min, iniciar,
  pausar, reiniciar, barra de progreso y aviso al terminar), **sonidos ambientales locales**
  (lluvia, ruido marrón, oleaje y viento sintetizados con Web Audio, sin archivos ni descargas;
  volumen y detener, se paran al ocultar la pestaña) y **selector de fondo** (aurora, negro OLED,
  océano, atardecer) que guarda `page_theme` en `config.txt`; y **clima opcional** (opt-in en
  Ajustes con ciudad: `weather_enabled`/`weather_place`; solo si está activado se incluye el
  widget y hace `fetch` a Open-Meteo geocoding/forecast; desactivado no añade HTML ni red).
  Todo en un solo renderer bajo
  demanda; sin procesos extra permanentes ni peticiones de red salvo el clima opt-in. El render es puro en el núcleo
  (`render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`); la fachada CEF inyecta la
  configuración activa y la marca `RUST · CEF VIEWS`, y `handle_action` conserva la acción de
  fondo sobre `state::STATE`/`config::save`. La URL `data:` de inicio se cachea en
  `state::new_tab_url` por buscador/tema/acento (se invalida sola al cambiar la config) y
  `html::data_url` usa tabla hexadecimal en vez de `format!` por byte (`0,061 ms` frente a
  `0,907 ms` por 30 KB), así que abrir pestañas y páginas internas cuesta menos CPU/asignaciones.
- **Juegos offline** (`crates/jupiter-core/src/games.rs`, fachada CEF en `src/games.rs`): página interna con **2048** (tablero 4×4, flechas/WASD,
  puntos/récord de sesión, nuevo juego), **Serpiente** (canvas 20×20, flechas/WASD, Espacio
  pausa/reanuda, reiniciar) y **Doom** (raycaster propio en canvas 480×300, **PR #79**: mapa
  laberinto 16×16, 5 demonios con IA que persiguen y atacan si tienen línea de visión, vida 100,
  munición 40, puntos, disparo con cono/cooldown y línea de visión, sprites billboard con
  z-buffer, minimapa, mira y overlays de daño/victoria/derrota; `W`/`A`/`S`/`D` o flechas para
  moverse y girar, Espacio o clic para disparar, botones Pausar/Reiniciar; sin assets externos,
  todo dibujado en canvas). Accesible desde **Ctrl+K → Juegos**. HTML/CSS/JS autocontenido sin
  red ni recursos externos; el temporizador de Serpiente y el bucle `setTimeout(16)` +
  `performance.now()` de Doom se paran al pausar/terminar/cambiar de juego u ocultar la pestaña.
  Hook `__jupiterGames` (`show`, `state`, `move`, `new2048`) y `__jupiterDoom` (`state`, `shoot`,
  `toggle`, `reset`, `key`) para pruebas. Sin procesos extra (vive en el renderer de su pestaña).
- **Descargas nativas** (`crates/jupiter-core/src/downloads.rs`, fachada CEF en `src/downloads.rs`,
  `src/client.rs`, `src/native_ui.rs`, `src/palette.rs`): los enlaces con `Content-Disposition: attachment` se guardan automáticamente
  en `~/Downloads` (`%USERPROFILE%\Downloads` en Windows) sin diálogo «Guardar como», con nombre
  saneado (sin rutas, controles, caracteres inválidos ni reservados de Windows) y único
  (` (1)`, ` (2)`…). Botón nativo **↓ N** en la barra (progreso `↓ N · P%`, tooltip con última
  descarga y carpeta; clic abre la página) y página interna **Descargas** (`Ctrl+K → Descargas`)
  con estado, URL, ruta y progreso. Acepta el permiso CEF `MULTIPLE_DOWNLOADS` para descargas
  repetidas (ver fallos CEF #18 y #19). Las operaciones neutrales `begin_download`/`update_download`
  y el permiso `allow_permission` pasan por `EngineBackend` (`TabDownloadHandler` y
  `TabPermissionHandler` reciben el `tab_id` desde `TabClient`; `CefBackend` delega en la
  fachada `src/downloads.rs` y acepta solo `multiple_downloads`). **PR #80**: la página
  Descargas añade **Abrir** / **Abrir PDF** (abre el archivo completado con la aplicación del
  sistema, y los PDF con su visor externo), **Abrir carpeta** (la del archivo o la carpeta de
  Descargas) y **Vaciar lista** (limpia los registros de la sesión sin borrar archivos del
  disco); las acciones `https://jupiter.invalid/downloads/{open,folder,dir,clear}` y la URL
  `https://jupiter.invalid/downloads` se interceptan en `RequestHandler::on_before_browse`.
  En Linux/macOS usa `xdg-open`/`open`; en Windows `ShellExecuteW("open")`.
  **PR #96**: las descargas en curso se pueden **pausar**, **reanudar** y **cancelar** desde la
  página Descargas (`.../downloads/{pause,resume,cancel}?id=N`, estado `Pausada` y botones
  Reanudar/Cancelar; barra de progreso congelada al pausar). El `DownloadItemCallback` de CEF se
  guarda por id en un `thread_local` de `src/downloads.rs` (hilo UI de CEF) y se suelta al
  completar, interrumpir o cancelar; `update_download` recibe `paused` (`is_paused()`), que se
  refleja en el estado y en el tooltip (pausadas aparte de «en curso»).
- **Idiomas es / en / ru (PR #98)** (`crates/jupiter-core/src/i18n.rs` +
  `crates/jupiter-core/locales/{es,en,ru}.txt`): catálogos `clave=texto` embebidos con cascada
  idioma pedido → inglés → español → clave. `language=auto|es|en|ru` en `config.txt` y selector
  en **Ajustes → Idioma** (Automático, Español, English, Русский) que se aplica al instante a la
  barra nativa (tooltips y nombres accesibles UIA) y a las páginas traducidas (Ajustes y
  Descargas). «Automático» lee el locale del SO (`GetUserDefaultLocaleName` en Windows;
  `LC_ALL`/`LC_MESSAGES`/`LANG` en Linux/macOS) y mapea variantes por prefijo (`es_ES.UTF-8`,
  `es-419`, `en-US`, `en_GB`, `ru-RU`…); locale neutro (`C`/`POSIX`) deja el idioma base (`es`) y
  uno no soportado cae a inglés. Añadir un idioma = archivo en `locales/` + una entrada en
  `LANGUAGES`; un test de paridad exige las mismas claves y placeholders en todos. **PR #100**
  añade la **Nueva pestaña** (reloj con fecha localizada, Pomodoro, sonidos, clima y fondo) y la
  **Paleta `Ctrl+K`** (grupos, acciones y textos del buscador) con los textos de JavaScript
  inyectados vía `i18n::js_bundle` (`window.__JUPITER_I18N`), etiquetas de acentos/fondos
  traducidas y tests que verifican que las claves JS existen en los tres catálogos. **PR #102**
  migra también **Privacidad, Escudos, Historial y Marcadores** (páginas, contadores,
  allowlist/categorías de bloqueo, importación de historial y JS de fecha/búsqueda vacía) y
  sus avisos de borrado. **PR #113** migra **Perfiles** (página y avisos de crear/renombrar/
  eliminar/cambiar). **PR #114** migra **Contraseñas** (bóveda: crear/desbloquear/bloquear,
  añadir/eliminar, mostrar/copiar, importar CSV, avisos, errores y JS). **PR #115** migra
  **Actualizaciones** y **Juegos** y cierra la fase 4: todas las páginas internas, avisos y JS
  están en es/en/ru; guía en [`docs/I18N.md`](docs/I18N.md).
- **Barra al estilo Brave, menú principal ☰ y Ajustes con barra lateral (PR #101)**:
  - Barra nativa más aireada: pestañas en una franja de 42 px y barra de herramientas de 58 px
    con **6 px de separación** (panel espaciador), `inside_border_horizontal_spacing 14`,
    `inside_border_vertical_spacing 7` y `between_child_spacing 8`; la barra de URL ya no queda
    pegada a las pestañas.
  - Botón **☰** al final de la barra (`Icon::Menu`) que abre un **menú nativo** (CEF
    `MenuModel` + `Window::show_menu`, anclado bajo la barra a la derecha) con Nueva pestaña
    (Ctrl+T), Nueva pestaña privada (Ctrl+Mayús+N), Historial (Ctrl+H), Marcadores
    (Ctrl+Mayús+O), Descargas, Contraseñas, Perfiles, Escudos, Actualizaciones, Buscar en la
    página (Ctrl+F), Imprimir… (`BrowserHost::print`), Configuración (Ctrl+,), Acerca de
    Jupiter Rust y Salir; los comandos se despachan en el siguiente ciclo del hilo UI
    (`DeferredMenuAction`) y el menú se reconstruye con el idioma activo.
  - **Ajustes rediseñados** (`crates/jupiter-core/src/settings.rs`): barra lateral con
    **Inicio, Apariencia, Navegación, Memory Saver, Escudos, Privacidad e Idioma**, buscador
    superior que filtra filas/tarjetas y muestra «Sin resultados» si no hay coincidencias, y
    solo la sección activa visible (nada de una columna larga con todo apilado). Inicio reúne
    accesos rápidos (Privacidad, Exportar/Importar ajustes, Contraseñas, Perfiles,
    Actualizaciones) y Restablecer ajustes. Las acciones recuerdan la sección con
    `#view=<sección>` (el JS lo añade al enlace) y `src/settings.rs` la guarda para recargar en
    la misma sección, también al cambiar de idioma. Responsive por debajo de 840 px (la barra
    lateral pasa a pestañas horizontales).
- **Privacidad y borrado de datos (PR #80)** (`crates/jupiter-core/src/privacy.rs`, fachada CEF
  en `src/privacy.rs`): página interna `https://jupiter.invalid/privacy` (también en **Ctrl+K →
  Privacidad** y botón en Ajustes) con contadores del perfil activo y botones para **borrar
  historial** (`history.txt`), **cookies** (gestor global de CEF con URL y nombre vacíos, todas
  las webs), **caché** (`RequestContext::clear_http_cache` en caliente + marcador
  `clear-cache.flag` que borra `<datos>/cef/cache` antes de inicializar CEF en el próximo
  arranque) y **vaciar la lista de descargas**, más **Borrar todo**. No toca marcadores,
  contraseñas de la bóveda, perfiles, ajustes, tema, sesión de pestañas ni archivos ya
  descargados en disco; avisos con el resultado y estado «Limpieza pendiente al reiniciar» si
  hay marcador.
- **Modo incógnito (PR #82)** (`src/browser.rs`, `src/engine.rs`, `src/state.rs`): **Ctrl+Mayús+N**
  o **Ctrl+K → Nueva pestaña privada** abre una pestaña incógnito con su propio
  `RequestContext` CEF **en memoria** (sin `cache_path` ni cookies persistentes, compartido por
  las pestañas privadas y soltado al cerrar la última para empezar limpio). No guarda historial
  (`history.txt`), no entra en `session.txt` ni en la pila de Ctrl+Mayús+T, Memory Saver no la
  duerme a disco, no inyecta el autollenado/guardado de contraseñas y los popups abiertos desde
  ella nacen privados. En la barra se marca con **◐** (y tooltip «Pestaña privada»); la página
  de nueva pestaña se titula «Nueva pestaña privada» y muestra un **aviso visible «Modo
  incógnito»** (PR #84: «Esta pestaña no guarda historial, cookies ni sesión al cerrarla. Las
  descargas sí se guardan en disco.», también al cambiar de fondo desde esa página). Las
  cookies/`localStorage` de una pestaña privada no se ven desde las normales y desaparecen al
  cerrar la última privada.
- **Páginas internas y tema común** (`src/history.rs`, `src/bookmarks.rs`, `src/settings.rs`,
  `src/shields_page.rs`, `src/palette.rs`, `src/games.rs`, `src/downloads.rs`, `src/privacy.rs`, `src/newtab.rs`,
  `src/update.rs`):
  HTML autocontenido con el rediseño oscuro tipo OpenCode/ytm-rs, tarjetas redondeadas, pills,
  badges, búsqueda instantánea y estados vacíos cuidados. El tema, el historial, los marcadores,
  los juegos, la paleta, las descargas, Ajustes, el inicio con widgets, la página de Escudos,
  Actualizaciones y el generador `data:` viven en
  `crates/jupiter-core/src/{page_theme,history,bookmarks,settings,games,palette,downloads,newtab,shields_page,update,html}.rs`
  (sin CEF/UI; `page_start_config`/`brand(tag)` parametrizables y render con `Config` + etiqueta
  de motor); `src/{page_theme,history,bookmarks,settings,games,downloads,newtab,shields_page,update}.rs` son fachadas CEF que
  inyectan la configuración activa y su marca (`Rust · CEF` general y `RUST · CEF VIEWS` en el
  inicio), y `src/palette.rs` inyecta la configuración y las pestañas del estado CEF
  conservando su cabecera propia `Paleta · Ctrl+K`. El tema inyecta los tokens de **acento y
  fondo** configurados
  en todas las páginas internas; el acento también colorea los detalles de la barra nativa
  (pestaña activa, estrella de marcador y Escudos). Historial
  (`Ctrl+H`) y marcadores (`Ctrl+Mayús+O`) con búsqueda instantánea.
  El historial persiste en `history.txt` (últimas 500 visitas) y los marcadores en `bookmarks.txt`.
  **Importar historial de otros navegadores** (PR #78): desde la página Historial (`Ctrl+H` o
  `https://jupiter.invalid/history`) el panel «Importar historial de otro navegador» ofrece botones
  para **Chrome/Chromium, Edge, Brave y Firefox** (busca la base `History` o `places.sqlite` más
  reciente en los perfiles estándar de `%LOCALAPPDATA%`/`%APPDATA%` o `~/.config`/`~/.mozilla`) y
  **Elegir archivo…** (diálogo nativo de CEF para perfiles personalizados). La lectura es SQLite
  en solo lectura (`rusqlite` con SQLite bundled; si el navegador está abierto se copia la base a
  temp con su `-wal`), convierte los timestamps (Chromium: µs desde 1601; Firefox: µs Unix), solo
  importa `http`/`https` y fusiona por URL quedándose con la visita más reciente y su título
  (`merge_history`, tope 500), sin tocar nada del otro navegador; la página muestra el aviso de
  visitas nuevas y ya existentes.
  La estrella de la barra (o Ctrl+D) añade/quita el marcador de la pestaña activa; los marcadores
  aparecen como chips clicables en la **barra de marcadores nativa** (Ctrl+Mayús+B la alterna y la
  preferencia se guarda en `config.txt`). **Importar marcadores**: el botón «Importar HTML» de la
  página de marcadores abre el diálogo nativo de archivo (`BrowserHost::run_file_dialog` con
  `BookmarkImportDialog`); el HTML Netscape/Chromium exportado por Chrome, Edge o Firefox se
  parsea en Rust (`parse_netscape_html`: atributos con comillas simples/dobles/sin comillas,
  entidades HTML y numéricas, solo `http`/`https`, sin duplicados) y se fusiona con los actuales
  (`merge_imported`, tope 1000); al terminar se recarga la página con un aviso de cuántos se
  importaron y omitieron (`page_url_with_notice`).
- **Contraseñas: bóveda local cifrada** (`crates/jupiter-core/src/passwords.rs`, fachada CEF
  `src/passwords.rs`): página interna (**Ctrl+K → Contraseñas** o enlace en el pie de Ajustes).
  La bóveda vive en `<datos>/vault.bin` (`JUPV1` + iteraciones + salt 16 B + nonce 12 B +
  AES-256-GCM con `ring`); la clave de 32 B se deriva de la contraseña maestra con
  PBKDF2-HMAC-SHA256 (210 000 iteraciones), no se guarda en disco y solo vive en memoria
  mientras está desbloqueada (se borra al bloquear o cerrar Jupiter). Permite crear la bóveda,
  desbloquear/bloquear, añadir o actualizar entradas (sitio normalizado a host, usuario,
  contraseña y nota), mostrarlas/ocultarlas, copiarlas al portapapeles, eliminarlas e
  **importar un CSV** de Chrome/Edge (`name,url,username,password,note`) o Firefox
  (`url,username,password,...`) con parser RFC 4180 (comillas, comas y saltos), límite 8 MB,
  sin duplicados por sitio+usuario y tope 2000 entradas; el CSV se elige con el diálogo nativo
  de CEF. La página no usa la red. **Autollenado y guardado en webs**: con la bóveda desbloqueada,
  al terminar de cargar una página web (`on_load_end` → `EngineBackend::inject_password_helper`)
  se inyecta un ayudante (`login_helper_script`) que solo lleva las credenciales de ese host o
  subdominio (`site_matches`: `example.com` aplica a `login.example.com`, nunca a
  `evil-example.com`): rellena usuario y contraseña si encuentra un formulario con
  `input[type=password]` vacío (dispara `input`/`change`, busca el usuario antes del campo o en
  hidden para formularios por pasos) y escucha el envío (`submit`, fase de captura). Al enviar
  avisa por consola con el canal ligero de Jupiter (`__JUPITER_PW_SAVE__<usuario>|<contraseña>`
  urlencoded → `classify_console_message` → `EngineEvent::PasswordSave` →
  `passwords::save_from_login`), que añade la credencial o actualiza la existente de ese
  (sitio, usuario) sin duplicar. Si la bóveda está bloqueada no se inyecta nada y no se guarda
  nada. El script nunca recibe credenciales de otros sitios (el filtrado se hace en Rust antes de
  inyectar). Pendiente: sincronización.
- **Perfiles múltiples** (`crates/jupiter-core/src/profiles.rs`, fachada CEF `src/profiles.rs`):
  página interna (**Ctrl+K → Perfiles** o enlace en el pie de Ajustes) para crear, renombrar,
  eliminar y cambiar de perfil. `profiles.txt` (en la carpeta de datos base) guarda el activo y
  la lista; el perfil **Principal** (`default`) sigue usando la carpeta base tal cual
  (compatibilidad con los datos existentes) y el resto vive en `<base>/profiles/<id>`, cada uno
  con su propio `config.txt`, sesión, historial, marcadores, contraseñas y perfil CEF (cookies y
  caché). `config::data_dir()` resuelve la carpeta del perfil activo al arrancar. Crear usa un
  id seguro derivado del nombre (`slugify`, sin rutas); renombrar no cambia la carpeta; eliminar
  no permite el Principal ni el activo y borra la carpeta del perfil. **Usar** guarda `active`,
  relanza Jupiter con el nuevo perfil y cierra la ventana actual (si ese perfil ya estaba abierto,
  la nueva instancia le reenvía la apertura y trae su ventana al frente). Como la instancia única
  va por `data_dir`, dos perfiles distintos pueden convivir abiertos.
- **Paleta de comandos (`Ctrl+K`)** (`crates/jupiter-core/src/palette.rs`, fachada CEF en `src/palette.rs`): página interna HTML autocontenida con
  pestañas abiertas (incluidas las dormidas, que despiertan al elegirlas), acciones (nueva
  pestaña, **nueva pestaña privada (incógnito)**, historial, marcadores, Escudos, ajustes, **Juegos**, **Descargas**, **Actualizaciones**,
  **Contraseñas**, **Perfiles**, **Privacidad**, mover pestaña a la izquierda/derecha,
  alternar barra de marcadores, cerrar),
  marcadores e historial reciente. Filtro instantáneo sin acentos, navegación con ↑/↓, Enter y
  Escape, y fila dinámica «Abrir URL» / «Buscar en el buscador configurado» (normaliza con
  `state::normalize_input`). Las acciones (`https://jupiter.invalid/palette?...`) se interceptan
  en `RequestHandler::on_before_browse` y se despachan al hilo UI; pulsar Ctrl+K dentro de la
  paleta no la duplica.
- **Zoom por página**: Ctrl+= / Ctrl+- en pasos de 0,5 (20 % aprox.) y Ctrl+0 para volver al 100 %.
- **Sesión persistente**: las pestañas web abiertas y las fijadas se autoguardan cada 5 s y al cerrar
  en `session.txt`; al arrancar se restauran con las de fondo **dormidas** (solo se carga la activa;
  las páginas internas no se guardan).
- **Menú contextual** estándar de CEF en el contenido web (atrás/adelante, recargar, copiar/pegar,
  imprimir…) más **Inspeccionar elemento** para abrir DevTools en el punto pulsado.
- **Iconos vectoriales** (`src/icons.rs`): 18×18 RGBA dibujados en Rust (atrás, adelante, recargar,
  +, cerrar, estrella de marcador, chincheta de pestaña fijada, luna, escudo) más el orbe de
  marca de 26×26 con gradiente radial cálido, sin fuentes de iconos ni emojis.
- **Favicons de pestañas** (`crates/jupiter-core/src/favicon.rs`, reexportado como
  `crate::favicon`; CEF avisa por `on_favicon_urlchange`): se descarga el icono en un hilo
  aparte con `ureq` (timeout 6 s, máx. 512 KB; URLs del propio sitio o `data:` y respaldo
  `/favicon.ico`, sin servicios de terceros), se decodifica con `image`
  (ICO/PNG/JPEG/GIF/WebP) a 16×16 y 32×32 RGBA premultiplicado, listo para la UI
  (`CefImage` a 1.0/2.0, WebView2 o Servo), y se pinta en el botón de la pestaña. Caché en
  memoria por URL; las dormidas muestran el icono al despertar.
- **Escudos** (`adblock-rust`, motor compartido en `crates/jupiter-core/src/shields.rs`,
  reexportado como `crate::shields`): EasyList + EasyPrivacy + filtros de uBlock Origin + quick-fixes
  (descarga en segundo plano, caché 7 días en `<data_dir>/lists-v2.txt`; lista básica integrada de
  respaldo en `crates/jupiter-core/resources/filters.txt`). Interruptor global y **por sitio**:
  allowlist persistente (`shields_allowlist`),
  contador real global y por dominio desglosado por tipo (scripts, imágenes, XHR, subframes,
  estilos, media, fuentes, otros). El botón **Escudos · N** de la barra abre la página interna
  del sitio actual (`crates/jupiter-core/src/shields_page.rs`, fachada CEF en `src/shields_page.rs`)
  con estado, stats, botón para eximir/activar el
  dominio, gestión de la allowlist, interruptores de **filtros cosméticos**, **scriptlets** y
  **avisos de cookies**, y reinicio de contadores. Corregido además el origen de la petición en
  `ResourceRequestHandler` usando `first_party_for_cookies`/`referrer` para que el bloqueo y las
  stats funcionen ya en la carga inicial.
  - **Filtros cosméticos**: selectores CSS de las listas (`url_cosmetic_resources`) + canal
    `__JUPITER_COSMETIC__` para clases/ids genéricos vistos en el DOM (`hidden_class_id_selectors`),
    inyectados como `<style>` al cargar la página.
  - **Scriptlets**: catálogo propio de recursos JS (`set/set-constant`, `remove-attr/class`,
    `cookie-remover`, `no-fetch-if`, `no-xhr-if`, `nowoif`, `noeval`, `nowebrtc`, `aopr/aopw`,
    `set-local-storage-item`) inyectados antes de los scripts de la página cuando las listas
    traen reglas `+js(...)`.
  - **Avisos de cookies**: lista integrada de selectores de CMP/banners habituales (OneTrust,
    Cookiebot, Didomi, Quantcast, Cookie Law Info, Complianz, etc.) + scriptlet de limpieza que
    también barre shadow DOM y desbloquea el banner aunque se añada tarde.
- **Adblock de YouTube** (`crates/jupiter-core/src/youtube.rs`, reexportado como `crate::youtube`): script `YT_ADBLOCK_SCRIPT` inyectado al crear el contexto V8 de
  youtube.com (antes de los scripts de la página) que poda `adPlacements`/`playerAds`/`adSlots`
  de `ytInitialPlayerResponse`, `ytInitialData`, `JSON.parse` y `fetch` de `/youtubei/v1/*`, y
  oculta huecos de anuncios con CSS. Probado A/B: sin script salía anuncio de 60 s
  (`adPlacements=1`); con script `adPlacements=0` y el vídeo arranca directo.
- **Memory Saver v3 configurable + archivo único a disco** (`src/browser.rs`,
  `crates/jupiter-core/src/memory.rs`, `crates/jupiter-core/src/config.rs`,
  `crates/jupiter-core/src/page_state.rs`):
  - Las pestañas inactivas se **duermen** pasado un tiempo configurable: se pide antes a la
    página un **snapshot de formularios y scroll**, se escribe su estado (título + URL +
    historial de navegación + snapshot) en `<data_dir>/paging.bin`, un **archivo único gzip**
    con un registro por pestaña (`flate2`; sigue leyendo los antiguos `paging/tab-<id>.page`
    gzip o texto plano), se quita su `BrowserView` y se destruye su proceso renderer; la RAM se
    libera. Al hacer clic se lee el registro, se recrea el navegador y al terminar la carga se
    restauran scroll y controles (`JSON.parse` escapado; nunca contraseñas, `file` ni `hidden`).
  - **Política por sitio (`sleep_never`)**: dominios (y subdominios) que nunca se duermen
    automáticamente; se gestiona desde Ajustes → Memory Saver o en `config.txt`. El botón luna
    (`Dormir`) y `★ Fijar` siguen mandando en manual.
  - **Audio-aware**: un script inyectado en cada página (`MEDIA_WATCH_SCRIPT` en `app.rs`) avisa
    por consola si hay un `<video>`/`<audio>` reproduciéndose; la pestaña se marca con `♪` y no
    se duerme mientras suena.
  - **Dormir por presión de memoria (LRU)**: `crates/jupiter-core/src/memory.rs` (reexportado
    como `crate::memory` en `src/main.rs`) consulta la RAM física disponible
    (`GlobalMemoryStatusEx` en Windows, `/proc/meminfo` en Linux). Si baja de `min_free_mb`
    (512 por defecto; 0 = no), se duerme la pestaña elegible menos usada, una por tick de 5 s.
  - **Atrás/adelante propios**: el historial se guarda por pestaña en Rust y viaja en el registro,
    así que sobrevive a dormir/despertar.
  - Marcas en la barra: `●` activa, `○` despierta, `◌` dormida (sin cargar o paginada), `★` fijada
    (no dormir) y `♪` reproduciendo audio/vídeo.
  - **Arranque con pestañas de fondo dormidas**: al restaurar la sesión todas nacen dormidas (sin
    `BrowserView` ni renderer) y solo se carga la activa; las de fondo cargan al hacer clic.
  - Botones de estrella (Fijar / Fijada), luna (Dormir) y **indicador nativo `◌ N · ~X MB`** de
    pestañas dormidas y RAM estimada liberada en la sesión (PSS de procesos en Linux; variación
    de RAM disponible como respaldo). Clic en el indicador abre Ajustes.
  - Configuración editable en `<data_dir>/config.txt` (o desde Ajustes, Ctrl+,):
    `memory_saver=1`, `sleep_after_secs=300` (0 = nunca), `min_free_mb=512`,
    `sleep_never=dominio1.com,dominio2.com`, `show_bookmarks_bar=1`,
    `search_engine=google|duckduckgo|bing`, `shields_enabled=1`,
    `shields_allowlist=dominio1.com,dominio2.com`, `cosmetic_filters=1`, `scriptlets=1`,
    `cookie_notices=1`, `accent=violet|blue|emerald|amber|rose`,
    `page_theme=aurora|black|ocean|sunset`, `mica=0` (Windows 11 experimental). Se relee al
    arrancar.
  - `<data_dir>` es `%LOCALAPPDATA%\JupiterRust` en Windows y `$XDG_DATA_HOME/JupiterRust`
    (por defecto `~/.local/share/JupiterRust`) en Linux/Unix. Ahí viven `config.txt`,
    `session.txt`, `history.txt`, `bookmarks.txt`, `lists-v2.txt` y `paging.bin`.
  - Equivalente real a la "paginación de Windows": no se puede volcar a disco el heap vivo de un
    renderer de Chromium, así que se guarda el estado de la pestaña (incluidos formularios/scroll
    en `paging.bin`) y se mata el proceso (hibernación, como Chrome Memory Saver).
  - Medido en Windows (release, working set): reposo 5 procesos / 293 MB; 3 pestañas despiertas
    7 / 419 MB → con las 2 de fondo dormidas 5 / 306 MB. En Linux/Xvfb (v3): 3 despiertas
    9 procs / 503,7 MiB PSS → 2 dormidas 7 procs / 462,6 MiB (−41,1 MiB) y 0,60 % CPU.
- **Rendimiento** (`src/app.rs`, switches aplicados en `on_before_command_line_processing`):
  - Windows: `--disable-direct-composition` (workaround del crash del proceso GPU de Chromium 158
    en la GPU AMD de esta PC; con el flag el GPU vive y decodifica por hardware).
  - Linux: `AcceleratedVideoDecodeLinuxGL`, `VaapiIgnoreDriverChecks`, `--ignore-gpu-blocklist`
    (ver [`docs/BENCHMARK.md`](docs/BENCHMARK.md); en Skylake HD 520 `vainfo` no trae VP9/AV1 y
    YouTube decodifica por software).
  - Ambos: `disable-features=SpareRendererForSitePerProcess,AudioServiceOutOfProcess`, y
    `disable-background-networking`, `disable-component-update`, `disable-sync`, `no-pings`.
- **CDP opcional (apagado por defecto)**: `JUPITER_CDP_PORT=9222` (o el puerto que se quiera)
  activa la depuración remota para automatización/pruebas externas; sin esa variable no se abre
  ningún puerto. El uso normal de consola/inspector es con el DevTools integrado (`F12`).

## Rendimiento medido (Windows/Victus, release, working set sumado)

| Escenario | Procesos | RAM (WS) | Notas |
|---|---|---|---|
| Reposo en `example.com` — fase 1 (UI React + sin tuning) | 9 | ~510 MB | — |
| Reposo — fase 2 (tuning de procesos, UI React aún) | 6 | ~393 MB | — |
| Reposo — **fase 3 (interfaz nativa Rust + tuning)** | **5** | **~302 MB** | — |
| Reposo, 1 pestaña nueva — Fase 6 | 5 | 293 MB | CPU 0,16 % total (0,02 de un núcleo) |
| Reposo, nueva pestaña — rediseño CEF Views | 5 | 304 MB | CPU 0,11 % total (0,01 de un núcleo); +11 MB por la página interna nueva |
| 3 pestañas despiertas (`example.com`, `example.org`) | 7 | 419 MB | privada 248 MB |
| 3 pestañas, **2 dormidas** (Memory Saver v2) | **5** | **306 MB** | privada 189 MB; páginas gzip 66–67 B |
| Arranque, 4 pestañas **todas despiertas** (antes) | 8 | 477 MB | privada 249 MB; 4 renderers |
| Arranque, 4 pestañas **1 activa + 3 dormidas** | **5** | **278 MB** | privada 149 MB; 1 renderer |
| Reposo, nueva pestaña — paleta Ctrl+K (Fase 8a) | 5 | 320 MB | privada 217 MB; CPU 0,16 % total (0,02 de un núcleo); GPU 97 MB |
| Reposo, inicio con widgets/aurora/violeta (Fase 8a-2, 2026-12-21) | 5 | 307 MB | privada 198 MB; CPU 0,14 % total (0,02 de un núcleo); perfil temporal aislado |
| YouTube 4K60 AV1 forzado por CDP | 7 | 1295 MB | 0,23–0,25 de un núcleo; AV1 `powerEfficient=true` (HW) |

- YouTube (calidad 4K AV1 + Opus puesta a mano): ~0 frames perdidos de 711, ~0,78 de un núcleo
  entre renderer + GPU. Medido antes de quitar el renderer de la UI; con la UI nativa hay un
  renderer menos (~70 MB) y el proceso GPU es el que más pesa con 4K (buffers del decodificador).
- En Windows/Victus la decodificación **AV1 4K sí va por hardware** (`mediaCapabilities` da
  `powerEfficient=true`, `smooth=true`; el renderer+GPU gastan ~0,25 de un núcleo frente a
  ~2,76 en el ThinkPad Linux por software). Ver [`docs/BENCHMARK.md`](docs/BENCHMARK.md).
- El `.exe` pesa ~7 MB; el runtime de CEF en `target\release\` suma ~435 MB en 243 archivos.
- **Inicio con widgets y temas** (Linux/Xvfb aislado, release, 2026-12-19; PSS sumado):
  reposo en nueva pestaña **6 procesos / 457 MiB PSS / 333 MiB privada / 3,0 % de un núcleo**
  frente a **6 / 435 / 314 / 3,7 %** del `master` anterior en el mismo entorno (Δ +22 MiB PSS
  por el DOM/CSS de widgets en el mismo renderer; el reloj de minutos no gasta CPU extra y
  activar segundos cada segundo subía a 6,3 % bajo compositing software). Medido también en
  vivo: reloj, Pomodoro, sonidos, cambio de fondo, Ajustes con acento/fondo/Mica y reset.
  Detalle y metodología en [`docs/BENCHMARK.md`](docs/BENCHMARK.md); capturas
  `docs/capturas/despues-inicio-widgets.png`, `despues-ajustes-apariencia.png` y
  `despues-inicio-acento.png`. **Validación Windows/Victus (2026-12-21)**: build release MSVC
  y 77 tests OK (66 bin + 11 `jupiter-core`); en reposo **5 procs / 307 MiB WS / 198 privada /
  0,14 % total (0,02 de un núcleo)**; reloj, Pomodoro, Web Audio real (`state: running`, los 4
  sonidos, volumen, detener, parada al ocultar pestaña), accesos, fondos/acento/reset y atajos
  reales `Ctrl+,`/`Ctrl+T`/`Ctrl+W` validados en vivo. **Mica**: DWM acepta
  `DWMWA_SYSTEMBACKDROP_TYPE` (38: 2↔1) y marco oscuro/esquinas Win11, pero las capturas
  on/off son idénticas porque CEF Views pinta fondo opaco; se queda experimental y apagado por
  defecto. Capturas `despues-inicio-widgets-windows.png`, `despues-inicio-acento-windows.png`
  y `despues-ajustes-apariencia-windows.png`.
- **Resto del carril 0 Windows/Victus (2026-12-21)**:
  - **DevTools**: `F12`/`Ctrl+Mayús+I`/`Ctrl+Mayús+J`, cierre desde la ventana DevTools y clic
    derecho → `panel=elements`; 5 procs / 319 MiB WS cerrado → 6 / 589 abierto → 5 / 389 tras
    cerrar (captura `despues-devtools-windows.png`).
  - **Memory Saver v3**: `sleep_never=localhost`, 3 pestañas 7 procs / 411 MiB WS / 225 priv →
    2 dormidas 5 / 324 / 209 (−87 WS, −16 priv, 0 CPU), `paging.bin` 262 B/2 registros,
    formulario+scroll restaurados sin contraseña ni `hidden`, indicador `◌ 2 · ~33 MB`
    (`despues-memory-saver-v3-windows.png`).
  - **Descargas**: `informe final.txt` + `informe final (1).txt` (20 B, `MULTIPLE_DOWNLOADS`),
    `_.._evil.txt` y `_CON.txt` saneados dentro de `Downloads` temporal, `lento.bin`/`lento (1).bin`
    320 KB con `↓ 6 · 40%`, tooltip y layout 125 %, clic abre `Descargas` (6 registros) y
    `Ctrl+K → Descargas` (`despues-descargas-windows.png`,
    `despues-descargas-pagina-windows.png`).
  - **`EngineBackend` smoke**: navegación por barra, `F5`, `Alt+←/→`, zoom `Ctrl++`/`Ctrl+0`
    (dpr 1,25→1,369→1,25), `Ctrl+F` `1/1` + `Esc`, `execute_script` vía snapshot MSv3 y
    `window.open` → pestaña nueva (`NewTabRequested`); sin procesos extra. Juegos #10: smoke
    en Windows de la página 2048/Serpiente con canvas renderizado.

- **DevTools integrado** (Linux/Xvfb, release, 2026-12-19): cerrado **6 procs / 439,5 MiB PSS /
  314,1 privada / 4,0 % de un núcleo**; abierto **7 procs / 625,4 MiB PSS / 456,4 privada**;
  cerrar vuelve a 6 procs (caché inmediata 504,1 MiB). `F12`, `Ctrl+Mayús+I/J`, cierre desde
  DevTools y clic derecho → `panel=elements` validados con `xdotool` en Xvfb.
- **Juegos offline** (Linux/Xvfb, release, 2026-12-19): 6 procs siempre; nueva pestaña
  448,8 MiB PSS / 4,0 % CPU → Juegos 2048 idle 459,5 MiB / **0,6 %** → Serpiente pausada
  480,3 MiB / **0,5 %** (sin temporizador; en Xvfb el cursor del buscador pesa más).
- **Memory Saver v3** (Linux/Xvfb, release, 2026-12-19): 3 pestañas despiertas 9 procs /
  503,7 MiB PSS / 338,9 privada → 2 dormidas 7 procs / **462,6 MiB / 316,3 privada** (−41,1 MiB)
  y 0,60 % CPU; `paging.bin` 277 B gzip con 2 registros, snapshot de formulario/scroll restaurado
  sin contraseña ni hidden; indicador `◌ 2 · ~22 MB`.
- **Descargas nativas** (Linux/Xvfb, release, 2026-12-19): 3 descargas locales con nombre
  duplicado (`informe final (1).txt`) y `filename="../../evil.txt"` saneado dentro de Descargas
  (`_.._evil.txt`, sin salir de la carpeta); botón `↓ 3`, tooltip y página Descargas validados,
  `Ctrl+K → Descargas` y clic en el botón nativo abren la página. Sin procesos extra: nueva
  pestaña 7 procs / 465,8 MiB PSS / 319,0 privada / 3,4 % CPU → Descargas 7 procs / 466,2 MiB /
  306,1 privada / 0,9 % CPU. Captura `docs/capturas/despues-descargas.png`.
- **Flags CEF experimentales** (Linux/Xvfb, rama `experiments/cef-flags-gabriel-linux`, sin
  merge, 2026-12-19): 3 pestañas + 6 iframes cross-site, 3 reps/candidato. Baseline 12 procs /
  6 renderers / 584,65 MiB PSS; `SitePerProcess` off 10/4/564,95 (−3,4 %, −4,9 % privada);
  `--renderer-process-limit=2` 10/4/575,49; combo A+B 8/2/571,70 (privada +0,7 %). Regresión
  6/6 OK; **ninguno se promociona** (ganancia modesta y reduce aislamiento). Detalle/parches
  en `experiments/cef-flags/`.
- **PoC WebView2 159** (Windows/Victus, rama `experiments/webview2-windows` `c8e0f45`, sin merge
  ni promoción, 2026-12-21): `jupiter-webview2-poc` de **409 KB** + runtime Edge WebView2
  159.0.4402.72 del sistema (1143 MB/921 archivos compartidos), sin runtime CEF empaquetado.
  Nueva pestaña **7 procs / 327 MiB WS / 159 MiB privada / 0,02 núcleo** vs CEF **5 / 307 / 198
  / 0,02**; `example.com` 7/338/160/0; YouTube 1080p60 AV1 8/979/686/0,21; **4K60 AV1
  8/1103/844/0,42** (1 frame perdido/15 s) vs CEF 7/1289/1147/0,24–0,25; arranque 608 ms vs
  1663 ms. Bloqueo local por `WebResourceRequested` (403 sin red), cosméticos por script de
  inicio, `F5`/`Alt+←/→`/`F12`, formulario/`localStorage` y `example.com`/Wikipedia/GitHub/HN/
  YouTube OK; `mediaCapabilities` H.264 1080p, AV1 4K y VP9 4K `powerEfficient=true` (H.264/AAC
  que el CEF oficial no trae). **Decisión: no promocionar** (falla la puerta de ≥30 % menos
  RAM/procesos y +75 % CPU en 4K); queda como laboratorio Windows / posible modo ligero.
  Captura `despues-webview2-poc-windows.png`; detalle en `docs/BENCHMARK.md` y `REPORT.md` en
  la rama.
- Detalle de estas mediciones, capturas y matrices en [`docs/BENCHMARK.md`](docs/BENCHMARK.md).

### Cómo medir y comparar

- **RAM**: `Get-Process -Name jupiter-rs | Measure-Object WorkingSet64 -Sum` (o
  `Get-CimInstance Win32_Process -Filter "Name='jupiter-rs.exe'"` para ver el tipo de cada proceso:
  browser, gpu-process, renderer, utility).
- **CPU/GPU**: medir el **delta de tiempo de CPU** de todos los procesos `jupiter-rs` en una
  ventana de 10 s reproduciendo el mismo vídeo 4K (`Get-Process` → `CPU`), y comparar con Firefox y
  Chromium en la misma máquina, misma calidad (forzada), mismos códecs y sin extensiones.
  Ojo con el "% de CPU" del Administrador de tareas: es porcentaje de **todos** los hilos; 1 % de
  12 hilos = 0,12 de un núcleo. La medición de referencia en Linux (1 % en 4K) es la referencia a batir:
  en Windows nuestro prototipo iba en ~0,78 de un núcleo (renderer + GPU); hay que medir igual en
  Linux con VA-API y ver qué parte es el sitio (YouTube JS) y qué parte es decodificación.
- Para vídeo: `document.querySelector('video').getVideoPlaybackQuality()` (frames perdidos) y
  `movie_player.getStatsForNerds()` (códecs/resolución).
- **Reducir más**: dormir pestañas de fondo (Memory Saver propio), y en Windows investigar por
  qué el renderer de YouTube usa tanto CPU (¿AV1 software? ¿compositing?) frente a VA-API en Linux.

## Compatibilidad y motores

- **Firefox/Gecko no se puede embeber** en un shell propio: Mozilla no mantiene API de embedding
  para terceros. Un "Firefox en Rust" no existe; lo más cercano sería un fork de Firefox
  (C++/XUL/JS, no Rust) o controlar Firefox como proceso externo (no es un navegador propio).
  GeckoView es solo Android.
- **Servo/Verso** sí es un motor en Rust y se puede embeber, pero sigue experimental: sin
  extensiones, compatibilidad web incompleta, DRM/códecs limitados. Propuesta: **track
  experimental en el repo** (p. ej. `experiments/servo-shell/` o rama `servo`) para comparar su
  evolución; el track principal sigue siendo CEF/Chromium.
- **Extensiones de Chrome (Web Store o descomprimidas)**: **no se pueden cargar en CEF 158**. La API
  de extensiones de CEF/Chromium (`LoadExtension` / `CefExtensionHandler`) fue eliminada en
  Chromium M128. No es un pendiente de implementación: CEF ya no trae ese soporte. Alternativas:
  usar Chrome/Edge como proceso externo o WebView2 en Windows (no embebible con nuestra UI), o
  reimplementar funciones concretas de forma nativa (como ya hacemos con Escudos). El puerto CDP
  puede activarse con `JUPITER_CDP_PORT=9222` para automatizar/pruebas con herramientas externas
  (por defecto está apagado).
- **Códec H.264/AAC**: el build oficial de CEF 158 no los trae (sí VP9, AV1, Opus, MP3). El
  seguimiento de alternativas (WebView2/Edge, decodificación del SO, builds con códecs, fallback
  «Abrir en el navegador del sistema» del menú ☰) está en [`docs/CODECS.md`](docs/CODECS.md).
  El estado de las ramas experimentales (WebView2, WebKitGTK Linux, wry/Tauri, Servo, egui) y
  sus mediciones está en [`docs/EXPERIMENTOS.md`](docs/EXPERIMENTOS.md).
  YouTube va perfecto con AV1/VP9; para MP4 H.264/AAC (X, Instagram, muchas webs) hay que decidir:
  build de CEF con códecs propietarios (compilar desde fuente es muy pesado; hay builds de
  comunidad como `godwinmix-cef`, con riesgo de terceros) o WebView2/Edge en Windows (trae códecs
  y runtime compartido, pero sin extensiones Chrome y solo Windows).
- **Identificación como Google Chrome (WhatsApp/Meta)**: CEF 158 ya envía un `User-Agent` de
  Chrome puro (`Chrome/158.0.0.0`), pero su `Sec-CH-UA` y `navigator.userAgentData.brands` de
  build Chromium no incluyen «Google Chrome» (solo «Chromium» y «Not.A/Brand»). Algunos inicios
  de sesión (p. ej. WhatsApp Web de Meta) rechazan eso como navegador no reconocido. Jupiter
  completa `Sec-CH-UA` (y `Sec-CH-UA-Full-Version-List` si el sitio la pide) en
  `ResourceRequestHandler::on_before_resource_load` (`client.rs`) y redefine
  `navigator.userAgentData` antes de los scripts de la página (`app.rs`, `on_context_created`)
  con la marca **Google Chrome** y la versión real del UA. Validado el 2026-12-22: WhatsApp Web
  carga la pantalla de login (`Scan to log in`, `Log in with phone number`) sin aviso de
  navegador no compatible (no se probó un login real con cuenta). El detalle está en el fallo
  CEF #23.

## Compilar y ejecutar

**Windows** (requiere Rust MSVC, VS Build Tools 2022 con C++ y CMake+Ninja; ver `scripts/build.cmd`):

```powershell
scripts\build.cmd build --release
.\target\release\jupiter-rs.exe
```

**Linux** (Rust, cmake, ninja, gcc/clang):

```bash
scripts/build.sh build --release
LD_LIBRARY_PATH=target/release ./target/release/jupiter-rs
```

Para desarrollo (`cargo run`) Cargo ya pone la ruta de `libcef.so`. Al ejecutar el binario
directamente hay que pasar `LD_LIBRARY_PATH` como arriba (o copiarlo junto al runtime de CEF).

**Release portable Linux x64** (generada con `scripts/package-linux.sh` y publicada en GitHub
Releases como `JupiterRust-<versión>-linux-x64.tar.gz` + `SHA256SUMS-linux.txt`):

```bash
sha256sum -c SHA256SUMS-linux.txt
tar -xzf JupiterRust-0.2.1-linux-x64.tar.gz
cd JupiterRust-0.2.1-linux-x64
./jupiter-rs.sh          # fija LD_LIBRARY_PATH y ejecuta ./jupiter-rs
```

Incluye el runtime CEF (`libcef.so`, locales, paks, SwiftShader/Vulkan) y `portable.txt`
(datos en `./data` junto al ejecutable; bórralo para usar `~/.local/share/JupiterRust`).
Requiere las bibliotecas de sistema habituales de Chromium/GTK 3 (en Debian/Ubuntu:
`libgtk-3-0 libnss3 libasound2 libgbm1 libx11-6 libxcomposite1 libxdamage1 libxrandr2
libatk-bridge2.0-0 libcups2 libpango-1.0-0 libcairo2 libxkbcommon0 libatspi2.0-0`).

`scripts/package-linux.sh` genera además `JupiterRust-<versión>-linux-x64.deb` (cuando
`dpkg-deb` está disponible): instala en `/usr/lib/jupiter-rs`, crea el lanzador
`/usr/bin/jupiter-rs`, `.desktop`, icono en `/usr/share/icons/hicolor` y documentación en
`/usr/share/doc/jupiter-rs`; los datos de usuario van a `~/.local/share/JupiterRust`. Se puede
probar sin instalar con `dpkg-deb -x <archivo>.deb <carpeta>` y ejecutando
`<carpeta>/usr/bin/jupiter-rs`. En Debian/Ubuntu: `sudo apt install
./JupiterRust-0.2.3-linux-x64.deb`.
`build.rs` fuerza en Linux que `libcef.so` sea el primer `DT_NEEDED` (antes que `libc.so.6`);
si no, CEF 158 aborta al arrancar con «close symbol missing» cuando una dependencia nativa
como `ring` adelanta `-lc` en el enlazado.

La primera compilación descarga CEF 158.1.1 (~1 GB descomprimido) y compila el wrapper C++:
~5–6 min; después, segundos. Cerrar la app antes de recompilar en release (Windows bloquea el .exe).
Para llevar el ejecutable a otra PC hay que copiar `jupiter-rs.exe` junto con el runtime de CEF de
`target/release/` (`libcef.dll`, `chrome_elf.dll`, `*.pak`, `icudtl.dat`, `locales/`, etc.).

## Estructura

```
jupiter-rs/
├─ Cargo.toml             workspace + binario jupiter-rs (depende solo de cef + jupiter-core)
├─ crates/jupiter-core/   núcleo Rust compartido sin CEF/UI (autocompletado, config, page_state, tema, historial, importar historial, marcadores, Ajustes, Escudos, juegos, paleta, memoria, descargas, nueva pestaña, favicons, youtube, atajos puros)
│  └─ resources/filters.txt lista básica de respaldo para los escudos
├─ build.rs               recursos Windows: icono, metadatos y manifest SegmentHeap (winresource)
├─ assets/                icono del proyecto (icon.sculta, icon-source.png, icon.png, icon.ico)
├─ scripts/build.cmd       compilación en Windows (MSVC + CMake + Ninja + Rust)
├─ scripts/build.sh        compilación en Linux/macOS
├─ scripts/make-icon.ps1   regenera icon.ico/icon.png (desde icon-source.png o el orbe 2D)
├─ scripts/render-icon-sculta.mjs  renderiza icon.sculta a icon-source.png (Sculta WASM, opcional)
├─ scripts/shot-window.ps1         captura una ventana con PrintWindow (PerMonitorV2; sin robar foco)
├─ docs/MAPA.md                    mapa de avances, cobertura funcional y cobertura «usuario promedio» (§2.3)
├─ scripts/package-windows.ps1     empaqueta portable (.zip) y prepara/compila el instalador Inno Setup
├─ scripts/release-windows.ps1     publica la release en GitHub con gh (portable + setup si existe; -DryRun)
├─ installer/jupiter-rs.iss        instalador Inno Setup 6 (por usuario, LZMA2, accesos directos)
├─ src/
│  ├─ main.rs              arranque: api_hash, execute_process, CefInitialize, run_message_loop
│  ├─ app.rs               CefApp, switches de rendimiento/GPU, inyección YouTube en renderer
│  ├─ engine.rs            capa de motor agnóstica (EngineBackend) + backend CEF actual
│  ├─ native_ui.rs         interfaz nativa (CEF Views): pestañas, barra, botones, Escudos
│  ├─ browser.rs           ventana, pestañas, navegación, callbacks, sesión
│  ├─ client.rs            handlers/delegados CEF: pestaña, adblock, teclado, menú, ventana
│  ├─ shortcuts.rs         fachada CEF de atajos (`handle`/`run`; `Command`/`command_for` y sus tests puros en `crates/jupiter-core/src/shortcuts.rs`)
│  ├─ page_theme.rs        fachada CEF del tema común (`crates/jupiter-core`: tokens, acentos, fondos, marca)
│  ├─ newtab.rs            fachada CEF del inicio con widgets (`crates/jupiter-core`: reloj, Pomodoro, sonidos, accesos, fondos; marca `RUST · CEF VIEWS` y acción sobre `STATE`)
│  ├─ games.rs             fachada CEF de juegos (`crates/jupiter-core`: 2048, Serpiente y Doom raycaster en página interna)
│  ├─ downloads.rs         fachada CEF de descargas nativas (`crates/jupiter-core`: carpeta Descargas, nombre único, página con Abrir/PDF/carpeta/pausar/reanudar/cancelar/vaciar lista y botón ↓ N)
│  ├─ privacy.rs           fachada CEF de Privacidad: borra historial, cookies y caché CEF (en caliente y al arrancar) y vacía la lista de descargas
│  ├─ palette.rs           fachada CEF de la paleta de comandos Ctrl+K (`crates/jupiter-core`: pestañas, acciones, marcadores, historial)
│  ├─ win_chrome.rs        DWM en Windows: título oscuro, esquinas Win11, marco y Mica opcional
│  ├─ settings.rs          fachada CEF de Ajustes Ctrl+, (`crates/jupiter-core`: render, opciones, `apply_query_to` y diálogos nativos de exportar/importar `config.txt`)
│  ├─ history.rs           fachada CEF del historial (`crates/jupiter-core`: disco y página Ctrl+H)
│  ├─ bookmarks.rs         fachada CEF de marcadores (`crates/jupiter-core`: disco y página Ctrl+Mayús+O)
│  ├─ shields_page.rs      fachada CEF de la página de Escudos (`crates/jupiter-core`: render, `parse_action` y `apply_action_to`)
│  └─ state.rs             AppState, handles de la UI nativa, normalización de URLs y `data:`
├─ crates/jupiter-core/src/
│  ├─ autocomplete.rs     sugerencias de la barra (historial + marcadores; puro, reexportado en `src/main.rs`)
│  ├─ config.rs           config.txt, sesión y paging.bin gzip (sin CEF)
│  ├─ favicon.rs          favicons: candidatos, descarga (`ureq`), decodificación (`image`) y 16/32 px RGBA premultiplicado (reexportado en `src/main.rs`)
│  ├─ page_state.rs       snapshot/restauración de formularios y scroll al dormir/despertar
│  ├─ memory.rs           RAM del sistema, huella PSS, indicador y orden LRU para Memory Saver
│  ├─ newtab.rs           página de inicio con widgets (reloj, Pomodoro, sonidos, accesos, fondos) y render puro con marca parametrizable
│  ├─ palette.rs          paleta de comandos Ctrl+K (pestañas, acciones, marcadores, historial)
│  ├─ page_theme.rs       tokens, acentos, fondos, `page_start` y `brand(tag)` parametrizables
  i18n.rs + locales/  textos es/en/ru (`Lang`, `match_locale`, `resolve`, `t`/`tf`; catálogos `es.txt`, `en.txt`, `ru.txt`)
│  ├─ settings.rs         página interna de Ajustes (Memory Saver/`sleep_never`, buscador, Apariencia, Escudos, reset y exportar/importar `config.txt` con `parse_import_text`/`write_export_file`/`read_import_file`) con render puro y marca parametrizable
│  ├─ history.rs          historial en disco y página interna Ctrl+H
│  ├─ bookmarks.rs        marcadores en disco y página interna Ctrl+Mayús+O
│  ├─ shields.rs         motor adblock-rust, allowlist, stats, cosméticos, scriptlets y cookies
│  ├─ shields_page.rs    página interna de Escudos (sitio actual, stats, filtros, allowlist) con render, `parse_action` y `apply_action_to` puros y marca parametrizable
│  ├─ games.rs           juegos offline (2048, Serpiente y Doom raycaster) en página interna
│  ├─ downloads.rs       descargas nativas (carpeta Descargas, nombre único, página `Descargas` con abrir/PDF/carpeta/pausar/reanudar/cancelar/vaciar lista y estado/indicador)
│  ├─ privacy.rs         página interna de Privacidad (borrar datos del perfil) y limpieza diferida de caché CEF (`clear-cache.flag`)
│  ├─ shortcuts.rs       `Command` y `command_for`: traducción pura de tecla + modificadores a orden (12 tests)
│  ├─ youtube.rs         script `YT_ADBLOCK_SCRIPT` de bloqueo de anuncios de YouTube (inyección temprana)
│  └─ html.rs             generador de URLs `data:` autocontenidas
```

## CI (GitHub Actions)

`.github/workflows/ci.yml` (PR #88) ejecuta en cada push a `master`, PR y manualmente
(`workflow_dispatch`):

- **Windows MSVC** (`windows-latest`): `scripts\build.cmd test --release --locked` y
  `scripts\build.cmd build --release --locked`.
- **Linux x64** (`ubuntu-latest`): instala `cmake`, `ninja-build`, `gcc`, `g++` y `clang`, y
  ejecuta `cargo clippy --release --locked --all-targets -- -D warnings`,
  `bash scripts/build.sh test --release --locked`,
  `bash scripts/build.sh build --release --locked` y comprueba con `readelf` que
  `libcef.so` precede a `libc.so.6` en `DT_NEEDED`.

Ambos jobs usan Rust stable (`dtolnay/rust-toolchain@stable`), caché de Cargo (`Swatinem/rust-cache@v2`
con clave por SO), `timeout-minutes: 60`, permisos de solo lectura y cancelación del run
anterior. Resultado medido en el PR #88: **Windows 2m27s, Linux 4m25s, 145 + 14 tests OK en los
dos y build release limpio** (la primera ejecución en frío de Windows tardó 7m0s). La
publicación automática de releases está en el workflow de release y la firma de código sigue
pendiente.

## Release automática

`.github/workflows/release.yml` (PR #90) publica una release en **tags `v*`** (y manualmente con
`workflow_dispatch`):

- Valida que el tag `vX.Y.Z` coincide con la versión de `Cargo.toml` (si no, falla).
- Ejecuta tests y build release (`scripts\build.cmd test/build --release --locked`), instala
  Inno Setup 6 con Chocolatey y empaqueta con `scripts\package-windows.ps1 -SkipBuild -Installer`
  (portable `.zip` + instalador `.exe`; falla si no se generó el instalador).
- Genera `dist\SHA256SUMS.txt` con los hashes de ambos paquetes, los muestra en el resumen del
  job y sube los tres archivos como artifact de GitHub Actions (14 días).
- Si el evento es un tag `v*` (o `workflow_dispatch` con `publish=true`), crea la
  [GitHub Release](https://github.com/gabrielmolletones19-star/jupiter-rs/releases) con
  `gh release create <tag> ... --generate-notes` y `GITHUB_TOKEN` (`contents: write`).
- `workflow_dispatch` con `tag` vacío y `publish=false` hace un **dry-run** (compila, empaqueta,
  hashea y sube artifact sin publicar release). El script manual `scripts/release-windows.ps1`
  sigue disponible como alternativa local.

Validado en vivo el 2026-12-22:

- Dry-run `workflow_dispatch` (run `51128072629`): **OK en 14m51s** (tests, build, Inno Setup 6,
  portable + instalador, `SHA256SUMS.txt`, artifact; publicación omitida).
- Release real con tag `v0.2.0` (run `51131407741`): **OK en 6m24s**, publicación creada:
  [Jupiter Rust 0.2.0](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.0)
  con `JupiterRust-0.2.0-portable.zip` (198 751 295 B, SHA-256
  `bc244b820e5f95b1efa3c4621b08e132b6552f5f6f09fc306ff4d3120d231c37`),
  `JupiterRust-setup-0.2.0.exe` (144 636 186 B, SHA-256
  `af7a18fb597e854c65d8a44a8c85ed16d167da8fa1de482f116eb47033bf0b95`) y `SHA256SUMS.txt`.
- Dry-run `v0.2.1` (run `51203652876`): **OK en 5m49s**. El primer run del tag (`51204744563`)
  falló al empaquetar porque la caché de `target` de Rust limpiaba `libcef.dll`; corregido con
  `cache-targets: false` (PR #121). Release real `v0.2.1` (run `51205208235`, relanzada con
  `workflow_dispatch`): **OK en 9m43s**, publicación creada:
  [Jupiter Rust 0.2.1](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.1)
  con `JupiterRust-0.2.1-portable.zip` (198 973 531 B, SHA-256
  `201f20e143b2022f85b66751a793e1176afc9960ca5ad001ded40272914c592b`),
  `JupiterRust-setup-0.2.1.exe` (144 714 833 B, SHA-256
  `d12b385e2265504c7dbf682e796be3e980098fd53ad3bec42b2db324cdd2d80c`) y `SHA256SUMS.txt`;
  asset Linux x64 añadido después: `JupiterRust-0.2.1-linux-x64.tar.gz` (387 959 860 B,
  SHA-256 `94c7ffe313791ce0fbfff6b6c5e1c8dfcca88511d7b7fd8cb6e18ee462dd1666`,
  `SHA256SUMS-linux.txt`), compilado con `scripts/package-linux.sh` y probado desde el
  paquete extraído en Xvfb (`portable.txt` → datos en `./data`, segunda instancia, sin
  huérfanos).
- Release real `v0.2.2` (run `51214987758`, tag con nuevo job Linux): **Windows 12m25s + Linux
  10m23s**, publicación creada:
  [Jupiter Rust 0.2.2](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.2)
  con `JupiterRust-setup-0.2.2.exe` (144 716 879 B, SHA-256
  `466e0ce52acebbf9ee376561a83d9bf71d278ced14c825b61b58e1c76411e7c7`),
  `JupiterRust-0.2.2-portable.zip` (198 980 378 B, SHA-256
  `6b42ce67af8062d044c0145c4929af8e33a245c8ce3562150b4e2db7469fec0a`),
  `JupiterRust-0.2.2-linux-x64.tar.gz` (388 026 520 B, SHA-256
  `aeccb3866cd14c7be1968d6a6ca7564f8e7274f41b5a6a9c44567ec02bd13dc2`),
  `JupiterRust-0.2.2-linux-x64.deb` (271 295 128 B, SHA-256
  `33462cbf14b75626aebc6bed3edffbfbaf29bf04d379631ada03f99da51eda60`) y checksums
  `SHA256SUMS.txt`/`SHA256SUMS-linux.txt` (digests verificados contra GitHub).
- Release real `v0.2.3` (run `51594338838`): **Windows 12m53s + Linux 6m54s**, publicación
  creada:
  [Jupiter Rust 0.2.3](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3)
  con `JupiterRust-setup-0.2.3.exe` (144 724 489 B, SHA-256
  `2148fa5685b4109f941de14bbe72c73ff030931b6a9dbaa1bc25ca989533f3d1`),
  `JupiterRust-0.2.3-portable.zip` (199 003 762 B, SHA-256
  `3939e74f10d399e18addf69a012222981dada4f1396e61d3f47336341d870cbc`),
  `JupiterRust-0.2.3-linux-x64.tar.gz` (388 044 263 B, SHA-256
  `4db003998e11991f0f2763c1df0669fe73178943c342e9a29eb3e6090a2e0814`),
  `JupiterRust-0.2.3-linux-x64.deb` (271 313 552 B, SHA-256
  `18d5beea7d379f85057adffefc0907736e1fc442f01100eddd91649b89542cf1`) y checksums
  `SHA256SUMS.txt`/`SHA256SUMS-linux.txt`.

## Distribución Windows (portable e instalador)

Última release publicada: **[v0.2.3](https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3)**
(2026-12-24), generada por el workflow de release automática con jobs Windows y Linux:
`JupiterRust-setup-0.2.3.exe` (144 724 489 B), `JupiterRust-0.2.3-portable.zip`
(199 003 762 B) con `SHA256SUMS.txt`; `JupiterRust-0.2.3-linux-x64.tar.gz` (388 044 263 B),
`JupiterRust-0.2.3-linux-x64.deb` (271 313 552 B) con `SHA256SUMS-linux.txt`. Incluye
`LICENSE`, `THIRD-PARTY-NOTICES.md` y `CREDITS.html` en el paquete. La `v0.2.2`, `v0.2.1`,
`v0.2.0` y `v0.1.0` quedan como releases históricas; ver [`CHANGELOG.md`](CHANGELOG.md).

> **Aviso de Windows SmartScreen (v0.2.3)**: el instalador y el portable **aún no están
> firmados** con certificado de código. Al ejecutarlos, Windows puede mostrar «Windows protegió
> tu PC»; pulsa **Más información → Ejecutar de todas formas** (o usa el portable) y, si
> quieres, verifica el SHA-256 con `SHA256SUMS.txt`. La firma está en el issue
> [#105](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/105).

`scripts/package-windows.ps1` empaqueta el build release con el runtime de CEF:

- `dist\JupiterRust-<versión>-portable.zip` (con `portable.txt`): se descomprime y se ejecuta
  `jupiter-rs.exe`; todos los datos van a `data\` junto al exe (**188,6 MB comprimido**
  en v0.1.0; 433,6 MB descomprimido con `libcef.dll`).
- `dist\payload\` para Inno Setup; con `-Installer` y **Inno Setup 6** (`ISCC.exe`, 6.7.3
  instalado vía winget en `%LOCALAPPDATA%\Programs\Inno Setup 6`) se genera
  `dist\JupiterRust-setup-<versión>.exe` (`installer\jupiter-rs.iss`: instalación por usuario sin
  UAC por defecto, LZMA2/ultra, accesos directos y desinstalador). Compilación v0.1.0: **137,2 MB**
  en 152,4 s; probado en carpeta temporal con `/VERYSILENT /NOICONS /DIR=…` (238 archivos,
  433,6 MB, exe instalado arranca y crea `config.txt`, desinstalador deja 0 restos; ver
  `docs/BENCHMARK.md`).

La página interna **Actualizaciones** (`Ctrl+K → Actualizaciones` o el pie de Ajustes) lee el
último release publicado en GitHub (`api.github.com/repos/gabrielmolletones19-star/jupiter-rs/
releases/latest`), muestra la versión instalada y, si hay una nueva, enlaza el asset
`JupiterRust-setup-*.exe` (o el portable `*-portable.zip`) con su tamaño y SHA-256 (digest que
expone GitHub) para que lo descargue el gestor nativo de descargas o el **aplicador nativo**
(«Instalar automáticamente»: descarga con Rust, verifica SHA-256, lanza el instalador y reinicia).
La última release publicada es
**https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.2.3** (2026-12-24);
la primera release fue
**https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/v0.1.0** (2026-12-22) con
`JupiterRust-setup-0.1.0.exe` (143 879 582 B, digest
`sha256:bad94eafdf28076c4f959687e0a4204627c50e4832c7f5fec259551e85c817d1`) y
`JupiterRust-0.1.0-portable.zip` (197 743 476 B, digest
`sha256:a03a8907609ae1ef01b6887850809aa61a237bc4834cc112aff639e4108341be`); los hashes locales
coinciden con los de GitHub, la página real muestra «Estás al día» (0.1.0 = v0.1.0) y el
aplicador real responde «ya tienes la última versión» sin descargar. Para publicar futuras
versiones: `scripts\package-windows.ps1 -SkipBuild -Installer` y
`scripts\release-windows.ps1 -Tag vX.Y.Z -NotesFile notas.md -SkipPackage`.

## Feedback, errores y comunidad

Jupiter Rust está abierto a feedback y reportes de errores de la comunidad. Al participar
(issues, Discussions, PRs o cualquier canal del proyecto) aceptas el
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) (Contributor Covenant 2.1): sé respetuoso y, si
presencias o sufres comportamiento inaceptable, repórtalo en privado a
[@gabrielmolletones19-star](https://github.com/gabrielmolletones19-star).

- **¿Un bug?** Abre un
  [issue con la plantilla de error](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/new/choose)
  indicando versión/commit, sistema operativo, instalación (instalador, portable o compilado) y
  pasos para reproducir. Adjunta capturas o `chrome_debug.log` solo si no contienen cookies,
  tokens ni datos personales.
- **Límites conocidos antes de reportar**: H.264/AAC y DRM/Widevine (CEF oficial no los trae),
  extensiones de Chrome (API eliminada en Chromium M128), PDF que se abre con el visor externo
  del sistema, arrastrar pestañas con el ratón, i18n y bloqueo de huella/proxy. El detalle y el
  plan están en [`docs/MAPA.md`](docs/MAPA.md) y [`docs/PLAN-EJECUCION.md`](docs/PLAN-EJECUCION.md).
- **¿Preguntas, experiencias o ideas?** Pásate por
  [GitHub Discussions](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions)
  (categorías Ideas, Q&A y Show and tell); para bugs concretos, mejor un issue. Si quieres
  empezar a contribuir, hay issues marcados como *good first issue* (arrastrar pestañas,
  accesibilidad, etc.).
- **¿Una idea o mejora?** Usa la plantilla de propuesta (o Ideas en Discussions); si puedes
  implementarla, manda un PR (ver [`CONTRIBUTING.md`](CONTRIBUTING.md)). El CI de GitHub
  Actions prueba Windows MSVC y Linux x64 con cada PR.
- **¿Un problema de seguridad?** No lo publiques en un issue: sigue [`SECURITY.md`](SECURITY.md)
  (Security → Advisories → Report a vulnerability).
- **¿Reutilizar código?** La licencia permite uso comercial y derivados, pero exige atribución
  visible (ver «Licencia» y [`LICENSE`](LICENSE)); incluye tu crédito en «Acerca de»/«Créditos»
  o en la documentación del producto.
- **Descargas y versiones**: el instalador y el portable se publican en
  [GitHub Releases](https://github.com/gabrielmolletones19-star/jupiter-rs/releases) (última
  publicada: **v0.2.3**; ver [`CHANGELOG.md`](CHANGELOG.md)). Indica
  siempre la versión o commit que probaste; `master` es la rama estable CEF y los experimentos
  viven en ramas `experiments/*`.

## Licencia

Jupiter Rust se publica bajo la **Jupiter Rust Attribution License 1.0 (JRAL-1.0)**: ver
[`LICENSE`](LICENSE). Permite usar, copiar, modificar, distribuir, integrar y vender el proyecto
(también con fines de lucro), pero **exige una atribución visible** a Jupiter Rust y a Gabriel
Molletones en toda copia, obra derivada, producto, servicio, web o material promocional:

> «Basado en Jupiter Rust — © 2026 Gabriel Molletones» (con enlace al repositorio cuando sea
> razonable).

En aplicaciones con interfaz gráfica el crédito debe verse en una pantalla **«Acerca de»**,
**«Créditos»** o **«Licencias»** accesible desde el menú o la ayuda (no basta con el código
fuente); en webs, tiendas o material promocional debe mencionarse en la descripción del producto.
No se puede ocultar ni quitar el crédito. Si un uso concreto no permite atribución visible
(white-label, dispositivo sin UI…), hay que pedir permiso previo por escrito por GitHub.
Es una licencia **personalizada** (no OSI/SPDX): GitHub la mostrará como «Other/View license»;
el texto completo y las condiciones están en `LICENSE` y el resumen de terceros en
`THIRD-PARTY-NOTICES.md`.

- El runtime **CEF/Chromium** que se descarga al compilar y se empaqueta en portable/instalador
  tiene licencias propias (**BSD-3-Clause** y terceros de Chromium; se conserva `CREDITS.html`).
- Las dependencias Rust de `Cargo.lock` son mayoritariamente **MIT OR Apache-2.0**, con
  excepciones como `adblock` (**MPL-2.0**), `ring`/`rustls` (**ISC/Apache-2.0**) o datos
  **Unicode-3.0**.
- `crates/jupiter-core/resources/filters.txt` es un subconjunto de reglas de **EasyList**
  (CC BY-SA 3.0 / GPLv3, conserva su atribución; no se reclama bajo la licencia del proyecto);
  la lista completa se descarga en tiempo de ejecución.
- `sculta-3d` (GPL-3.0) es solo una herramienta opcional de desarrollo para regenerar el icono;
  no se enlaza en el ejecutable.

El resumen completo de terceros está en [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).
Al enviar un PR aceptas que tu aporte se publique bajo la Jupiter Rust Attribution License 1.0.

## Fallos de CEF/cef-rs ya resueltos (para que no vuelvan a morder)

1. **Varias BrowserViews en una ventana**: usar `RuntimeStyle::ALLOY` (el estilo CHROME solo
   permite una). En BoxLayout vertical, `cross_axis_alignment: STRETCH` para que las barras y la
   página ocupen todo el ancho.
2. **RenderProcessHandler efímero** (cuando había Message Router): el router del renderer tenía
   que vivir en una estática; ya no aplica al no haber IPC para la UI.
3. **`wrap_window_delegate!` / `wrap_textfield_delegate!`** con `struct X;` generan código que no
   compila en cef-rs 158; usar `struct X {}`.
4. **`ureq` 3** necesita la feature `rustls` para https (con `native-tls` hace panic).
5. **`adblock-rust`** sin la feature `single-thread` para que `Engine` sea `Send + Sync`.
6. **Cierre de ventana**: cerrar todos los navegadores en `can_close` y en `on_window_destroyed`
   llamar `close_all_browsers()` + `quit_message_loop()` (si no, quedan procesos huérfanos).
7. **GPU AMD + DirectComposition (Chromium 158)**: crash en bucle; `--disable-direct-composition`
   lo evita manteniendo la decodificación por hardware.
8. **Enter en el Textfield nativo**: en CEF Views puede llegar como `RAWKEYDOWN`/`CHAR`, no solo
   `KEYDOWN`; comprobar `windows_key_code == 13 || character == 13` y tipo != `KEYUP`.
9. **Cerrar una pestaña (Alloy) sin fugar su proceso**: `LifeSpanHandler::do_close` de la pestaña
   debe devolver `1`. Si devuelve `0`, CEF manda el cierre al `can_close` de la ventana principal y
   el `Browser`/renderer queda vivo. `close_tab` quita la `BrowserView` y llama `close_browser(1)`;
   con `do_close = 1` se destruye el proceso (probado en Xvfb: 2→1 páginas y 7→6 procesos).
10. **Atajos con el foco en un `<input>`**: `Ctrl+W` lo consume Blink en campos editables antes de
   llegar a `OnKeyEvent`. Atender atajos en `KeyboardHandler::on_pre_key_event` (antes del
   renderer) y en `TextfieldDelegate::on_keyboard_event` / `WindowDelegate::on_keyboard_event`
   para los widgets nativos.
11. **VA-API en Linux (CEF 158)**: la feature vigente es `AcceleratedVideoDecodeLinuxGL`
   (renombrada en Chromium 131); `VaapiVideoDecodeLinuxGL` ya no existe en `libcef.so`. Aun con el
   flag nuevo, en Intel HD 520 Skylake `vainfo` no expone VP9/AV1 y el CEF oficial no trae H264;
   YouTube va por software (`docs/BENCHMARK.md`).
12. **Fondos oscuros en CEF Views**: `View::set_background_color` se resetea solo con
   `ViewDelegate::on_theme_changed`. Reaplicar el color en ese callback (paneles, ventana y
   botones); si no, el tema claro pinta fondo blanco bajo iconos/textos claros.
13. **Favicons**: CEF no descarga el icono; `DisplayHandler::on_favicon_urlchange` solo entrega una
    `CefStringList` de URLs (a veces primero `/favicon.ico` y luego el `<link rel=icon>`). Se
    descarga con `ureq` en un hilo, se decodifica con `image` y se pinta con `Image::add_bitmap`
    (1.0/2.0) en el `LabelButton` de la pestaña; imagen y texto conviven sin tocar el layout.
14. **Acciones de la paleta desde páginas `data:`**: los enlaces a
    `https://jupiter.invalid/palette?...` se interceptan en `RequestHandler::on_before_browse`
    (devolver 1 cancela la navegación) y se posponen con `post_task(ThreadId::UI)` antes de
    cerrar/activar pestañas o llamar `frame.load_url`, para no destruir el `Browser` dentro de su
    propio callback.
15. **DevTools con CEF Views (`ShowDevTools`)**: con pestañas en `CefBrowserView` hay que pasar un
    `CefClient` no nulo (si no, CEF avisa “Creating a chrome browser without a client” y falla) y,
    si el `LifeSpanHandler` de la pestaña está implementado, marcar
    `use_default_window = true` en `LifeSpanHandler::on_before_dev_tools_popup`; de lo contrario
    CEF intenta un popup Views-hosted sin `BrowserView` y crashea en
    `CefBrowserPlatformDelegateChromeViews::NotifyBrowserCreated`. `DevToolsClient` en
    `client.rs` aporta cliente + `do_close = 1` + atajos para cerrar/evitar DevTools anidados.
    Con `show_dev_tools(..., Some(Point{x,y}))` se abre directamente inspeccionando el elemento.
16. **Widgets en páginas internas `data:`**: el origen es opaco (no hay `localStorage` fiable),
    así que el fondo/acento viven en `config.txt` vía acciones `jupiter.invalid/newtab?bg=...` y
    `jupiter.invalid/set?...`. Además, actualizar el reloj cada segundo repinta toda la página
    bajo compositing software (~3 % de un núcleo en Xvfb); el reloj se actualiza al minuto y los
    segundos solo se activan con clic (`newtab.rs`). Los sonidos se sintetizan con Web Audio y se
    detienen al ocultar la pestaña para no pelear con Memory Saver.
17. **Mica en Windows con CEF Views**: `win_chrome.rs` aplica `DWMWA_SYSTEMBACKDROP_TYPE` (38) y
    `DWMWA_MICA_EFFECT` (1029) best-effort, y `native_ui::window_background()` deja la ventana
    transparente cuando `mica=1`. **Validado en Victus (Win11 26H2 build 26300, 2026-12-21)**:
    DWM acepta 20 (oscuro), 33 (esquinas) y 38 (2 con Mica ↔ 1 sin Mica), pero las capturas de
    ventana on/off sobre la misma página son idénticas (0 píxeles de diferencia) porque las
    vistas hijas de CEF Views pintan su propio fondo opaco; los atributos 34–36 y 1029 devuelven
    `0x80070057` en esa build (se ignoran). Se mantiene opt-in (`mica=0` por defecto) y sin
    promocionar como efecto visual; en Linux es no-op.
18. **Descargas en cef-rs 158 (`DownloadHandler`)**: `ImplDownloadHandler::can_download` devuelve
    `false` por defecto en el wrapper Rust (aunque el C++ base devuelve `true`); si solo se
    implementa `on_before_download`, CEF cancela la descarga antes de llamarlo. Sobrescribir
    `can_download` devolviendo `1`; en `on_before_download` llamar
    `BeforeDownloadCallback::cont(path, 0)` (sin diálogo «Guardar como») y devolver `1`.
19. **Descargas múltiples**: a partir de la segunda descarga del mismo sitio Chromium pide el
    permiso `CEF_PERMISSION_TYPE_MULTIPLE_DOWNLOADS` (`OnShowPermissionPrompt`); sin manejador
    CEF lo ignora (`CEF_PERMISSION_RESULT_IGNORE`) y el archivo no se guarda aunque el servidor
    responda. `TabPermissionHandler` acepta ese permiso (`PermissionRequestResult::ACCEPT`) y
    deja los demás permisos en el flujo por defecto.
20. **`PermissionRequestTypes::get_raw()` depende del SO en cef-rs 158**: en los bindings de
    Windows devuelve `i32` y en Linux `u32`, mientras `on_show_permission_prompt` recibe
    `requested_permissions: u32`. Sin normalizar (`get_raw() as u32`) el bit a bit no compila en
    Windows/MSVC (detectado al validar #13 el 2026-12-21).
21. **Ventana no redimensionable ni minimizable (cef-rs 158)**: `ImplWindowDelegate` trae
    `can_resize`, `can_maximize` y `can_minimize` con `Default::default()` = 0; si
    `MainWindowDelegate` no los sobrescribe devolviendo 1, la ventana nace con
    `WS_CAPTION|WS_SYSMENU` pero sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/`WS_MAXIMIZEBOX`, y el
    marco solo muestra cerrar (no se arrastran bordes ni minimiza). Implementados en
    `client.rs` (PR #62).
22. **Clicar una pestaña o su × cerraba el navegador (CEF Views)**: `on_button_pressed` se
    ejecutaba en el mismo callback del botón; activar/cerrar pestaña reconstruye o elimina los
    botones de la barra (incluido el pulsado) y destruir un `LabelButton` de CEF Views a mitad de
    su evento de clic tumbaba el proceso. Las acciones de `ActionButton` se despachan ahora con
    `post_task(ThreadId::UI, DeferredAction)` para ejecutarse en el siguiente ciclo del hilo UI
    (PR #64).
23. **Client Hints de CEF sin «Google Chrome» (WhatsApp/Meta, PR #99)**: `cef-rs 158` envía
    `Sec-CH-UA: "Not.A/Brand";v="24", "Chromium";v="158"` y
    `navigator.userAgentData.brands` sin la marca «Google Chrome» (aunque el `User-Agent` ya es
    `Chrome/158.0.0.0`). Meta/WhatsApp puede leer eso como navegador no reconocido (en Electron
    pasa algo parecido con su token `Electron/`). Se reescriben `Sec-CH-UA` y
    `Sec-CH-UA-Full-Version-List` en `AdblockHandler::on_before_resource_load` (`client.rs`,
    `set_header_by_name` solo si la cabecera ya existe) con la marca Google Chrome y se inyecta
    `CHROME_UA_DATA_SCRIPT` en `on_context_created` (`app.rs`) para sobrescribir
    `navigator.userAgentData` (brands, platform, mobile, `getHighEntropyValues`/`toJSON`) usando
    la versión del `User-Agent`. La constante `CHROME_MAJOR` de `client.rs` se actualiza junto
    con el major de `cef` en `Cargo.toml`.

## Qué falta (siguientes fases)

- **Plan de ramas y laboratorio**: ver **[`docs/PLAN-RAMAS.md`](docs/PLAN-RAMAS.md)** y el mapa
  operativo completo (avances, pendientes, ramas/worktrees, protocolo de medición y recuperación
  de contexto) en **[`docs/PLAN-EJECUCION.md`](docs/PLAN-EJECUCION.md)**. Main:
  completar `EngineBackend` (backends WebView2/Servo; el ciclo de vida de vista/pestaña está
  en PR #53, el de ventana/sesión en PR #54 y las cargas internas en PR #55), reutilizar todo el núcleo en Servo S2b (ya incluye `youtube`
  y la lógica pura de `shortcuts`, PR #50 mergeado), producto pendiente y ajustes CEF
  medidos (carril 0 de validación Windows #8–#18 cerrado el 2026-12-21; DevTools/inspección
  ya en `EngineBackend` con PR #30 mergeado; Memoria extraída a `jupiter-core` con PR #32
  mergeado; Descargas extraídas a `jupiter-core` con PR #34 mergeado; Nueva pestaña extraída
  a `jupiter-core` con PR #36 mergeado, `c1f5ad0`, `4b2b040`; Ajustes extraídos a `jupiter-core`
  con PR #38 mergeado, `126b993`, `d67c2e5`; PR #40 mergeado, `2e191ea`, `13e4907`, Autocompletado extraído
  a `jupiter-core`; PoC WebView2 medida y no promocionada); laboratorio
  paralelo: `experiments/servo-shell` (Servo, sin merge hasta pasar benchmarks/matriz;
  **S0–S5 validados; S5: congelado en laboratorio, no promocionar**).
- **Memory Saver v3**: hecho e integrado (política `sleep_never`, `paging.bin` único, snapshot
  de formularios/scroll e indicador de RAM liberada); validado en Linux y en Windows/Victus
  (2026-12-21).
- **Rediseño visual**: CEF Views pulido al look OpenCode/ytm-rs (barra nativa, páginas internas
  con `page_theme.rs` y DWM oscuro). Spike `egui + CEF OSR` descartado por CPU en 4K (ver
  [`docs/UI-EGUI.md`](docs/UI-EGUI.md) y `docs/capturas/`).
- **Investigación CPU/GPU en vídeo 4K**: comparativa formal contra Firefox/Chromium/Electron en
  la misma máquina (Linux ya medido; Windows/Victus confirmó AV1 por hardware en `BENCHMARK.md`).
- **Track experimental Servo** (`experiments/servo-shell`, rama sin merge; Verso quedó archivado):
  **S0–S5 validados** (`1558324`, sin merge): shell mínimo, navegación multitab + barra de
  dirección, mediciones Xvfb, build limpio normal 25:13 / `MOZJS_FROM_SOURCE=1` clang-19
  46:42, **S2c** (Memory Saver real + Escudos reales + paleta), **S3** (matriz de 15 escenarios
  reales, 15/15 salidas 0, 0 crashes), **S4a** (`media-gstreamer` + GStreamer 1.24.2, playback
  local VP9/VP8/H.264+AAC OK), **S4b/S2d** (WebGL1/2 reales con llvmpipe, WebGPU adapter/device
  Intel HD 520, audio aislado PipeWire sink nulo, historial propio 14/14 tras dormir/restore,
  H.264 progresivo remoto OK; **YouTube sigue sin reproducir** por falta de `MediaSource`/MSE
  en Servo 0.9.0; VA-API eliminado y audio audible no verificable; +18,60 MiB binario y
  +18–61 MiB PSS) y **S5** (`s5/REPORT.md`): **evaluación/puerta → se queda en laboratorio,
  no se promociona** (no cumple ≥30 % recursos con paridad + CPU/1080p no peor + matriz;
  MSE/YouTube, APIs web, VA-API, audio audible, chrome/popups, descargas sin API y DRM
  pendientes). Revisar releases mensuales de Servo y reabrir solo si cambia el balance;
  hitos S0–S4 y puertas en [`docs/PLAN-RAMAS.md`](docs/PLAN-RAMAS.md).
- **Completar funciones de usuario**: firma de código (certificado; el CI está en PR #88 y la
  release automática para tags `v*` en PR #90, ya validada con **v0.2.0**), sincronización
  opcional y arrastrar pestañas con el ratón (mover con Ctrl+Mayús+Pág. o desde la paleta ya
  está). Ya integrados: release **v0.2.0** publicada, licencia de atribución visible JRAL-1.0
  (PR #92), autoría/citación (PR #93), comunidad (PR #89), versión 0.2.0 + CHANGELOG (PR #91),
  release automática (PR #90), CI Windows+Linux, accesibilidad básica (foco visible, `prefers-reduced-motion`
  y `aria-label` en buscadores), exportar/importar ajustes, perfil aislado/portable, inicio con widgets (reloj, Pomodoro, sonidos, accesos,
  fondos, clima opcional con Open-Meteo), acentos/fondos/Mica, presets de tema JSON, DevTools/
  inspección, juegos offline 2048/Serpiente/Doom, descargas nativas con abrir/PDF/carpeta,
  **borrar datos de navegación (historial, cookies, caché, descargas)**, **modo incógnito**
  (Ctrl+Mayús+N, `RequestContext` en memoria), **Solo HTTPS opt-in** (PR #86), **exportar/importar
  ajustes**, **importar historial de
  Chrome/Edge/Brave/Firefox**, página **Actualizaciones** +
  **aplicador nativo** (descarga con Rust, SHA-256, `--apply-update`/`--after`) +
  `scripts/release-windows.ps1` + **instalador Inno Setup compilado/probado** + **release v0.1.0
  publicada** (setup + portable con digest SHA-256), **importar marcadores HTML**, **bóveda local
  de contraseñas cifrada + importar CSV + autollenado y guardado en webs**, **perfiles múltiples**
  y Memory Saver v3. En Windows/Victus ya compilan y pasan los
  **180 tests de `master`** (14 bin + 166 `jupiter-core`; PR #22 tema/historial/marcadores/html, Actualizaciones y Juegos en es/en/ru (cierre i18n fase 4) en PR #115, Contraseñas en es/en/ru en PR #114, Perfiles en es/en/ru y textos para Reddit/Facebook en PR #113, seguimiento de códecs/DRM y fallback en navegador del sistema en PR #112, i18n fase 3 (Privacidad, Escudos, Historial, Marcadores) y barra más cuidada en PR #102, rediseño de Ajustes con barra lateral/buscador, menú ☰ y más aire entre barras en PR #101, Nueva pestaña y Paleta traducidas (i18n fase 2) en PR #100, identificación como Google Chrome para WhatsApp/Meta en PR #99, idiomas es/en/ru con auto-detección de variantes en PR #98, pausar/reanudar/cancelar descargas en PR #96, nombres accesibles en barra nativa en PR #95, release v0.2.0 publicada y docs en PR #94, autoría/citación en PR #93, licencia de atribución visible JRAL-1.0 en PR #92, versión **0.2.0** + `CHANGELOG.md` en PR #91, release automática en PR #90, plantillas de comunidad en PR #89, CI Windows+Linux en PR #88,
  PR #24 Escudos, PR #26 Juegos, PR #28 Paleta, PR #30 DevTools, PR #32 Memoria,
  PR #34 Descargas, PR #36 Nueva pestaña, PR #38 Ajustes, PR #40 Autocompletado,
  PR #42 Página de Escudos, PR #44 Favicons, PR #46 inyección/snapshot, PR #48 descargas/permisos,
  PR #50 YouTube/atajos puros, PR #52 barra nativa más ostentosa, PR #53 ciclo de vida de
  vistas, PR #54 ventana/sesión, PR #55 cargas internas en `EngineBackend`, PR #56 caché de
  nueva pestaña, PR #57 clima opcional, PR #58 icono/SegmentHeap, PR #59 logo visible, PR #60 perfil/portable, PR #61 instancia única/URLs, PR #62 ventana redimensionable/minimizable, PR #63 tema personalizado `theme.conf`, PR #64 clic en pestañas/título de ventana, PR #65 barra de título sin texto, PR #66 mapa de cobertura/optimización, PR #67 reabrir pestaña cerrada, PR #68 empaquetado portable/instalador, PR #69 página de Actualizaciones, PR #71 importar marcadores HTML, PR #72 bóveda local de contraseñas, PR #73 perfiles múltiples, PR #74 autollenado de contraseñas, PR #75 aplicador nativo de actualizaciones + script de release, PR #76 presets de tema JSON, PR #77 instalador Inno Setup + release v0.1.0, PR #78 importar historial, PR #79 Doom offline, PR #80 privacidad/borrar datos + abrir descargas/PDF externo, PR #81 reordenar pestañas (teclado/paleta), PR #82 modo incógnito, PR #83 socket Unix para instancia única en Linux/macOS, PR #84 aviso de incógnito en la nueva pestaña, PR #85 exportar/importar ajustes, PR #86 Solo HTTPS opt-in y PR #87 accesibilidad básica mergeadas, más docs PR #70) y quedó validado en vivo el carril 0
  de #8–#18 (inicio con
  widgets/audio/Mica, fondos, acentos, atajos, DevTools, Memory Saver v3, descargas y smoke de
  `EngineBackend`, 2026-12-21). PR #30 (mergeado, `c9032bf`): DevTools e inspección expuestos en
  `EngineBackend` (`show_dev_tools`/`toggle_dev_tools`) y call sites migrados; PR #32 (mergeado,
  `0e3d54f`): `memory.rs` movido a `crates/jupiter-core/src/memory.rs` y reexportado en
  `src/main.rs`; siguen 84 tests (41 bin + 43 core). PR #34 (mergeado, `c53c3f4`, `a71a01e`):
  `downloads.rs` movido a `crates/jupiter-core/src/downloads.rs` con `render_page(records, dir, &Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF en `src/downloads.rs`;
  **85 tests** (38 bin + 47 core). PR #36 (mergeado, `c1f5ad0`, rama `feat/core-newtab-gabriel-windows`,
  código `4b2b040`): `newtab.rs` movido a `crates/jupiter-core/src/newtab.rs` con
  `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`, `apply_action_to` puro y
  fachada CEF en `src/newtab.rs`; **86 tests** (34 bin + 52 core). PR #38 (mergeado, `126b993`, `d67c2e5`,
  rama `feat/core-settings-gabriel-windows`): `settings.rs` movido a
  `crates/jupiter-core/src/settings.rs` con `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`,
  `apply_query_to` puro y fachada CEF en `src/settings.rs`; **87 tests** (30 bin + 57 core).
  PR #40 (mergeado, `2e191ea`, `13e4907`,
  2026-12-21): `autocomplete.rs` movido a `crates/jupiter-core/src/autocomplete.rs`
  (`pub mod autocomplete;`, antes de `bookmarks`) y reexportado en `src/main.rs`
  (`pub use jupiter_core::{autocomplete, config, memory, page_state, shields}`); sin CEF/UI ni
  dependencias nuevas; retirados `Bookmark`/`HistoryEntry` sin uso de las fachadas CEF
  `src/bookmarks.rs`/`src/history.rs`; **87 tests** (25 bin + 62 core), build release sin
  warnings. PR #42 (mergeado, `1437dc0`, `a22eb35`,
  2026-12-21): `shields_page.rs` movido a `crates/jupiter-core/src/shields_page.rs`
  (`pub mod shields_page;`, después de `shields`) con `parse_action`, `render_page`, `page_url`
  y `apply_action_to` puros y marca parametrizable; fachada CEF en `src/shields_page.rs`;
  3 tests movidos + 1 puro de marca/`parse_action`; retirados `page_start_config`/`brand` sin
  uso de `src/page_theme.rs` y `html_data_url` sin uso de `src/state.rs`; **88 tests**
  (22 bin + 66 core), build release sin warnings.
  PR #44 (mergeado, `9901b1c`, `549ddee`, 2026-12-21): `favicon.rs` movido a `crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre
  `downloads` y `games`) y reexportado en `src/main.rs` (`pub use jupiter_core::{autocomplete,
  config, favicon, memory, page_state, shields}`); `browser.rs`/`native_ui.rs`/`state.rs` siguen
  usando `crate::favicon::...` sin cambios; `image` pasa al core y el binario queda solo con
  `cef` + `jupiter-core`; `FaviconData`, límites, `candidates`, `decode_icon`, `premultiply`,
  `fetch`, caché y los 4 tests intactos (solo comentario de cabecera actualizado); **88 tests**
  (18 bin + 70 core), build release sin warnings.
  PR #50 mergeado (`15b951c`, `6d66cc7`, rama `feat/core-shortcuts-youtube-gabriel-windows`, 2026-12-21):
  `src/youtube.rs` movido a `crates/jupiter-core/src/youtube.rs` (`pub mod youtube;`, tras
  `shields_page`) con `YT_ADBLOCK_SCRIPT` y su comentario idénticos byte a byte, reexportado en
  `src/main.rs` (`pub use jupiter_core::{autocomplete, config, favicon, memory, page_state,
  shields, youtube};`); `src/app.rs` sigue usando `crate::youtube::YT_ADBLOCK_SCRIPT` sin
  cambios. La parte pura de `shortcuts` pasa a `crates/jupiter-core/src/shortcuts.rs`
  (`pub mod shortcuts;`, entre `shields_page` y `youtube`) con `Command`, `command_for`,
  constantes privadas y los 10 tests puros; `src/shortcuts.rs` queda como fachada CEF
  (`pub use jupiter_core::shortcuts::{Command, command_for}`, `handle` con filtro KEYUP/CHAR y
  `FLAG_IS_REPEAT`, `run` y su test). **88 tests** (18 bin + 70 core; sin cambio de conteo),
  release sin warnings.
  PR #46 (mergeado, `2cb67c2`, `8d76fd8`, rama `feat/engine-load-hooks-gabriel-windows`, 2026-12-21):
  `EngineBackend` suma `inject_shields(tab_id)` y `restore_snapshot(tab_id)`; `CefBackend` suelta
  el Mutex de `state()` antes de tocar CEF y `TabLoadHandler` (solo `tab_id`, sin `Arc<Shields>`)
  delega en el backend filtrando el frame principal; `FakeBackend` cubre `InjectShields`/
  `RestoreSnapshot`; **88 tests** (18 bin + 70 core), build release sin warnings.
  PR #48 (mergeado, `6c9c3d0`, `4abd391`, rama `feat/engine-downloads-gabriel-windows`, 2026-12-21): `EngineBackend` suma
  `begin_download`, `update_download` y `allow_permission`; `CefBackend` delega en
  `src/downloads.rs` y acepta solo `"multiple_downloads"`; `TabDownloadHandler` y
  `TabPermissionHandler` reciben `tab_id` y llaman al backend; `FakeBackend` cubre
  `BeginDownload`/`UpdateDownload`/`AllowPermission`; **88 tests** (18 bin + 70 core), build
  release sin warnings; sin merge.
  PR #53 (rama `feat/engine-lifecycle-gabriel-windows`, código `45b622c`, 2026-12-21):
  `EngineBackend` suma `attach_view(tab_id, url)`, `show_view(tab_id)`,
  `detach_view(tab_id)` y `close_all_views() -> usize`; `CefBackend` encapsula la creación
  de `BrowserView`, el cambio de visibilidad, el cierre de renderer al dormir/cerrar y el
  cierre de todos los navegadores; `browser.rs` delega en el backend y conserva el estado
  de pestañas, historial, Memory Saver y decisión de salir; `FakeBackend` cubre
  `AttachView`/`ShowView`/`DetachView`/`CloseAllViews`; **90 tests** (10 bin + 80 core),
  release sin warnings; smoke en vivo Windows/Victus con `Ctrl+T`/`Ctrl+W` (ventana real,
  perfil temporal, 5 procesos) sin crashes.
  PR #54 (rama `feat/engine-window-gabriel-windows`, código `03b434d`, 2026-12-21):
  `EngineBackend` suma `create_main_window() -> bool` (ventana principal + UI nativa +
  restauración de sesión), `set_window_title(title) -> bool` y `quit()` (salir del bucle de
  mensajes); `CefBackend` los implementa, `browser.rs` delega (init, activar pestaña, dormir,
  título y cierre) y `client.rs::on_window_destroyed` usa `quit()`; `FakeBackend` cubre
  `CreateMainWindow`/`SetWindowTitle`/`Quit`; **90 tests** (10 bin + 80 core), release sin
  warnings; smoke en vivo Windows/Victus con `Ctrl+T` y `Alt+F4` (cierre completo: 0 procesos
  restantes).
  PR #55 (rama `feat/engine-frame-nav-gabriel-windows`, código `b931ecc`, 2026-12-21):
  `client.rs::on_before_browse` resuelve el `tab_id` con `tab_id_for_browser` y las acciones
  internas de paleta, nueva pestaña, Ajustes y Escudos navegan con `engine::backend().navigate`
  (sin `frame.load_url` directo); **90 tests** (10 bin + 80 core), release sin warnings; smoke
  en vivo Windows/Victus: URL interna `https://jupiter.invalid/shields?site=example.com` desde
  la barra carga `Escudos - Jupiter Rust` y `Alt+F4` deja 0 procesos.
  PR #56 (rama `perf/newtab-url-cache-gabriel-windows`, código `b08c29c`, 2026-12-21):
  caché de `new_tab_url()` por `search_engine`/`page_theme`/`accent` en `AppState`
  (`newtab_url` + `newtab_cache_key` puro con test) y `html::data_url` con tabla hex y reserva
  3× (microbench: `0,907 ms` → `0,061 ms` por HTML de inicio de 30 348 B; render 0,013 ms);
  `client.rs` también usa `new_tab_url()` al cerrar acciones de inicio; **91 tests**
  (11 bin + 80 core; +1 test puro de clave), release sin warnings.
  PR #57 (rama `feat/clima-opcional-inicio-gabriel-windows`, código `dd3731f`, 2026-12-21):
  `Config` suma `weather_enabled` (false por defecto) y `weather_place` (`clean_place` puro:
  sin controles, espacios colapsados, máx. 64); Ajustes añade tarjeta **Clima** (toggle y
  formulario de ciudad); el inicio añade widget `Clima` con Open-Meteo (geocoding + forecast)
  solo si está activado, con estilos, estados de carga/error y escapado de la ciudad; la clave
  de caché de `new_tab_url` incluye ambos campos; tests nuevos de config/settings/newtab/clave;
  **94 tests** (11 bin + 83 core; +3), release sin warnings; captura
  `docs/capturas/despues-clima-inicio-windows.png` y smoke real en Windows/Victus (Madrid 7°,
  parcialmente nublado, máx 8°/mín 5°).
  PR #58 (rama `feat/build-windows-icono-segmentheap-gabriel-windows`, código `3776a31`,
  2026-12-21): `build.rs` con `winresource` (solo Windows) incrusta `assets/icon.ico` (planeta
  3D con anillo diseñado en `assets/icon.sculta`, renderizado con Sculta a `icon-source.png` y
  empaquetado por `scripts/make-icon.ps1`), `ProductName`/`FileDescription` y manifest con
  `SegmentHeap`; `src/main.rs` añade `windows_subsystem = "windows"` en release; `Cargo.lock`
  suma `winresource 0.1.34` (y dependencias de build). Medición Windows/Victus con nueva
  pestaña + 3 webs de fondo (2 reps): WS 698/714 → **682/679 MiB** y privada 429/460 →
  **415/416 MiB** (8 procesos igual, CPU similar); PE subsystem=2 (GUI) verificado; **94 tests**
  (sin cambio de conteo), release sin warnings; análisis de ytm-rs/Sculta en
  `docs/REFERENCIA-YTM-RS.md`.
  PR #59 (rama `feat/logo-visible-gabriel-windows`, código `2791349`, 2026-12-21): el logo
  de Júpiter se ve dentro de la app: `assets/icon-32.rgba`/`icon-64.rgba` (generados por
  `scripts/make-icon.ps1`) se usan en el botón de nueva pestaña (32×32) y en
  `Window::set_window_icon` (32/64 px), y en Windows `win_chrome::apply` aplica `WM_SETICON`
  con `ExtractIconExW` del propio exe (titlebar/alt-tab/taskbar) en vez del icono genérico de
  CEF; `premultiply_rgba` puro con test; **94 tests** (sin cambio de conteo), release sin
  warnings; smoke visual con captura en Windows/Victus (logo en titlebar, barra de pestañas
  y taskbar).
  PR #60 (rama `feat/perfil-portable-gabriel-windows`, código `4de0b9c`, 2026-12-21):
  `Config::data_dir()` resuelve modo portable (`portable.txt` junto al exe → `<exe>/data`) o
  `%LOCALAPPDATA%\JupiterRust` / XDG / HOME / temp con `resolve_data_dir` puro (cacheado en
  `OnceLock`) y test; `main.rs` configura `Settings.cache_path`/`root_cache_path` en
  `<datos>/cef` (`cache/` incluida) y `persist_session_cookies=1`, aislando cookies/caché del
  `CEF\User Data` global; **95 tests** (11 bin + 84 core; +1), release sin warnings; smoke real:
  perfil normal en `JupiterRust\cef` temporal (`--user-data-dir` verificado) y portable con
  `data\config.txt` + `data\cef` sin tocar `LOCALAPPDATA`; cierre con 0 procesos.
  PR #61 (rama `feat/instancia-unica-urls-gabriel-windows`, código `b0565a9`, 2026-12-21):
  módulo `src/single_instance.rs`: named pipe por perfil (`\\.\pipe\jupiter-rs-<fnv1a>`),
  `forward_to_running` antes de inicializar CEF, servidor en hilo (`CreateNamedPipeW`/
  `ConnectNamedPipe`/`ReadFile`), cola `PENDING` + tarea CEF `FlushPending` para abrir URLs
  recibidas con `normalize_input`/`open_tab` y `focus_window()` (`show`+`activate`); en
  `main` se encolan las URLs de `argv` y en `on_window_created` se vuelcan; en no-Windows
  `forward_to_running` es no-op (las URLs de `argv` sí se abren); test de helpers; **96 tests**
  (12 bin + 84 core; +1), release sin warnings; smoke real: 1.ª instancia 6 procs/1 ventana,
  2.ª con URL sale y abre `Escudos - Jupiter Rust` en la 1.ª, 3.ª solo trae al frente y sale,
  cierre 0 procesos.
  PR #62 (rama `fix/ventana-redimensionable-gabriel-windows`, 2026-12-21): `MainWindowDelegate`
  implementa `can_resize`, `can_maximize` y `can_minimize` devolviendo 1; cef-rs devuelve 0
  por defecto en esos callbacks y la ventana nacía sin `WS_THICKFRAME`/`WS_MINIMIZEBOX`/
  `WS_MAXIMIZEBOX` (no se podía redimensionar ni minimizar). Verificado en vivo: estilo
  `0x16CF0000` con los tres bits activos, minimizar/maximizar/restaurar OK y botones visibles
  en la barra de título (`docs/capturas/despues-ventana-botones-windows.png`); **96 tests**
  (sin cambio de conteo), release sin warnings; fallo CEF/cef-rs #21 documentado en README.
  PR #63 (rama `feat/theme-conf-gabriel-windows`, código `7465a42`, 2026-12-21):
  `page_theme` suma `ThemeOverride` + `parse_theme_override` (valores `#RRGGBB`),
  `theme_css_for(cfg)` (tokens efectivos con overrides), `ui_accent(cfg)` (color efectivo de
  la barra nativa) y derivación de `accent_2`/`accent_text` cuando solo se define `accent`;
  `config::load` lee `theme.conf` de la carpeta de datos (no se serializa en `config.txt`),
  `page_start_config` usa el tema efectivo, `native_ui` usa `ui_accent` en pestaña activa,
  sugerencias, marcador y Escudos, y Ajustes muestra nota "Tema personalizado"; tests nuevos
  de parseo/aplicación y nota; **98 tests** (12 bin + 86 core; +2), release sin warnings;
  smoke visual Windows/Victus con `theme.conf` (`accent=#ff7a1a`, `bg=#140d0a`) en barra e
  inicio.
  PR #64 (rama `fix/click-pestana-cierra-navegador-gabriel-windows`, 2026-12-21):
  `native_ui::ActionButton::on_button_pressed` despacha la acción con
  `post_task(ThreadId::UI, DeferredAction)` en vez de ejecutarla dentro del callback (activar o
  cerrar pestaña reconstruye/elimina los botones de la barra y destruir el pulsado en pleno
  evento de clic tumbaba el proceso; fallo CEF Views #22); además el título de la ventana queda
  fijo en `Jupiter Rust` (se quita el título de la pestaña repetido en la barra de título:
  `window_title_for` eliminado, `on_window_created` fija el título, `update_tab_title` ya no
  toca la ventana); **98 tests** (sin cambio de conteo), release sin warnings; smoke con
  pulsos directos al HWND: antes el clic en la zona de pestañas tumbaba el proceso (crashpad),
  ahora sobrevive a clics en títulos/X de pestaña y el título de ventana es `Jupiter Rust`.
  PR #65 (rama `fix/barra-titulo-sin-texto-gabriel-windows`, 2026-12-21): la barra de título de
  Windows queda sin texto (`set_window_title("")` en `on_window_created`): solo logo a la
  izquierda y botones — □ ✕ a la derecha; el título de la página vive únicamente en su pestaña
  y la app conserva `ProductName`/icono para taskbar y alt-tab; **98 tests** (sin cambio de
  conteo), release sin warnings.
  PR #67 (rama `feat/reabrir-pestana-cerrada-gabriel-windows`, 2026-12-21): `Command::ReopenClosedTab`
  para Ctrl+Mayús+T en `jupiter-core/src/shortcuts.rs`; `AppState::closed_tabs` (pila de hasta
  16 `ClosedTab { url, keep_awake }`, helper `push_closed_tab` que ignora vacías/`about:blank`);
  `close_tab` apila la pestaña web cerrada y `browser::reopen_closed_tab` la reabre activa con
  su `keep_awake`; tests nuevos de atajo y pila; **100 tests** (13 bin + 87 core; +2), release
  sin warnings; smoke de arranque con el binario final.
  PR #68 (rama `feat/empaquetado-portable-instalador-gabriel-windows`, 2026-12-21):
  `scripts/package-windows.ps1` arma `dist\payload` y `dist\JupiterRust-<versión>-portable.zip`
  (runtime CEF con lista blanca + `portable.txt` + README + icono) y, con `-Installer` e Inno
  Setup 6, compila `installer/jupiter-rs.iss` (instalación por usuario, LZMA2, accesos directos,
  desinstalador); `/dist` añadido a `.gitignore`; **100 tests** (sin cambio de conteo), release
  sin warnings; portable validado desde el zip extraído (arranca, crea `data\config.txt` y
  `data\cef` junto al exe, nada en `LOCALAPPDATA`, cierre 0 procesos); ISCC no instalado en
  esta PC (aviso claro y solo portable).
  PR #69 (rama `feat/actualizaciones-github-gabriel-windows`, 2026-12-21): página interna
  **Actualizaciones** (`crates/jupiter-core/src/update.rs` + fachada `src/update.rs`; acción
  `Action::Updates` en la paleta, enlace en el pie de Ajustes e intercepción de
  `https://jupiter.invalid/update` en `on_before_browse`). Muestra la versión del binario,
  consulta `api.github.com/.../releases/latest` con `fetch` al abrirse o al pulsar el botón,
  compara semver (incluye pre-releases) y enseña notas, tamaño, digest SHA-256 y enlace de
  descarga del instalador/portable (o «al día» / «todavía no hay releases» / error de red);
  solo acepta enlaces `https://github.com/` o `https://api.github.com/`. Manifest Windows con
  `PerMonitorV2` explícito. **103 tests** (13 bin + 90 core; +3), release sin warnings,
  `git diff --check` limpio; smoke con CDP en vivo (fetch real: 404 → «Todavía no hay releases
  publicadas»; mock de release v0.2.0 → ofrece `JupiterRust-setup-0.2.0.exe (187,9 MB)` y
  SHA-256) y captura `docs/capturas/despues-actualizaciones-windows.png`; añadido
  `scripts/shot-window.ps1` (PrintWindow con PerMonitorV2 para que la captura no se recorte al
  125 %).
  PR #70 (docs, `docs/cobertura-usuario-promedio-gabriel-windows`): `docs/MAPA.md` §2.3 con la
  medición honesta de «navegador para usuario promedio» (**~65 %**, rango 62–68 %) y pasos A–E.
  PR #71 (rama `feat/importar-marcadores-html-gabriel-windows`, 2026-12-21): importar marcadores
  desde HTML Netscape/Chromium (Chrome, Edge, Firefox): `IMPORT_URL`/`is_import_action`,
  `parse_netscape_html`, `merge_imported`, `import_html`/`import_file` y
  `render_page_with_notice`/`page_url_with_notice` en `crates/jupiter-core/src/bookmarks.rs`
  (+4 tests); botón «Importar HTML» en la página de marcadores; fachada `src/bookmarks.rs` con
  `BookmarkImportDialog` (`wrap_run_file_dialog_callback!`) y `prompt_import` usando
  `BrowserHost::run_file_dialog` (filtros `.html/.htm`); intercepción en `client.rs` y aviso al
  recargar. **107 tests** (13 bin + 94 core; +4), release sin warnings, `git diff --check` limpio;
  smoke CDP: botón presente y diálogo nativo abierto con el título correcto, cancelado con
  `WM_CLOSE` sin tumbar la app; captura `docs/capturas/despues-marcadores-importar-windows.png`.
  PR #72 (rama `feat/gestor-contrasenas-local-gabriel-windows`, 2026-12-21): **bóveda local de
  contraseñas** (`crates/jupiter-core/src/passwords.rs` + fachada `src/passwords.rs`). `ring`
  pasa a dependencia directa de `jupiter-core` (ya estaba en el árbol por `rustls`; `Cargo.lock`
  con una línea nueva): `vault.bin` con `JUPV1` + iteraciones + salt + nonce y AES-256-GCM,
  clave por PBKDF2-HMAC-SHA256 (210 000 iteraciones) solo en memoria; crear/desbloquear/bloquear,
  añadir/actualizar/eliminar entradas, mostrar/copiar, importar CSV RFC 4180 de Chrome/Edge/Firefox
  con diálogo nativo CEF (`PasswordImportDialog`), 8 tests nuevos (cripto, fidelidad, sitios, CSV,
  fusión, query, render por estados, acción de importar); `Action::Passwords` en la paleta con
  icono/comando propios, enlace **Contraseñas** en el pie de Ajustes e intercepción en
  `on_before_browse` (acción y diálogo). **115 tests** (13 bin + 102 core; +8), release sin
  warnings, `git diff --check` limpio; smoke CDP real con perfil temporal: crear bóveda, añadir
  `https://www.Example.com/login` → `example.com` con contraseña `s3cr3t!<&`, bloquear, master
  incorrecta → error, desbloquear y persistencia tras reiniciar; `vault.bin` de 125 B sin texto
  plano (`JUPV1`); diálogo CSV abierto/cerrado con `WM_CLOSE`; captura
  `docs/capturas/despues-contrasenas-windows.png`.
  PR #73 (rama `feat/perfiles-multiples-gabriel-windows`, 2026-12-21): **perfiles múltiples**
  (`crates/jupiter-core/src/profiles.rs` + fachada `src/profiles.rs`): `profiles.txt` en la carpeta
  base (`active=<id>` + `id<TAB>nombre`), `default` = Principal sobre la carpeta base y el resto en
  `<base>/profiles/<id>`; `config::base_data_dir()` nuevo y `data_dir()` resuelve el perfil activo;
  crear (slug seguro sin rutas, sin nombres duplicados, máximo 20), renombrar, eliminar (no
  Principal ni activo, borra la carpeta) y cambiar (guarda `active`, lanza una instancia nueva y
  cierra la ventana actual con `CloseWindowTask` en el hilo UI); página `Perfiles` con formularios
  y confirmaciones JS sin datos dinámicos; `Action::Profiles` en la paleta con icono/comando
  propios, enlace **Perfiles** en el pie de Ajustes e intercepción en `on_before_browse`;
  `html::percent_decode`/`parse_query` compartidos con contraseñas (+test); `scripts/shot-window.ps1`
  elige ahora la ventana visible más grande del proceso (el `MainWindowHandle` de .NET a veces
  apunta a una ventana auxiliar). **121 tests** (13 bin + 108 core; +6), release sin warnings,
  `git diff --check` limpio; smoke CDP real con perfil temporal: crear «Trabajo» → `profiles.txt`,
  cambiar → proceso nuevo con `profiles\trabajo\config.txt`, `session.txt`, `lists-v2.txt` y `cef\`
  propios y la carpeta base intacta; volver a Principal, renombrar «Trabajo 2026» y eliminar
  (carpeta borrada, `profiles.txt` con solo Principal); captura
  `docs/capturas/despues-perfiles-windows.png`.
  PR #74 (rama `feat/autollenado-contrasenas-gabriel-windows`, 2026-12-21): **autollenado y
  guardado de contraseñas en webs**: `passwords.rs` añade `PASSWORD_SAVE_PREFIX`, `site_matches`,
  `filter_credentials_for_url`, `credentials_for_url`, `save_from_login` (actualiza la credencial
  existente del host/subdominio o crea una nueva; solo con bóveda desbloqueada),
  `build_login_helper_script` (escapado JS seguro de credenciales) y `login_helper_script` (None
  si bloqueada o URL no web); 2 tests nuevos (filtrado por host/subdominio y escape/opt-in del
  script). `EngineBackend::inject_password_helper` (+ `FakeBackend`) inyecta el ayudante en
  `on_load_end` (frame principal) y `ConsoleSignal::PasswordSave` + `EngineEvent::PasswordSave`
  llevan el login enviado por consola a `save_from_login` (+test de clasificación). **123 tests**
  (13 bin + 110 core; +2), release sin warnings, `git diff --check` limpio; smoke real con
  servidor HTTP local (`127.0.0.1:8123`) y CDP: bóveda desbloqueada con `127.0.0.1` /
  `ana@example.com` / `claveVieja` → abrir `/login` y ver los dos campos autollenados → cambiar
  la contraseña a `claveNueva&<` y enviar → volver a Contraseñas y ver 1 sola entrada actualizada
  (sin duplicar).
  PR #75 (rama `feat/aplicador-actualizaciones-gabriel-windows`, 2026-12-21): **aplicador nativo
  de actualizaciones + script de release**: `jupiter-core/src/update.rs` suma `INSTALL_URL`,
  `ReleaseAsset`/`ReleaseInfo`, `parse_release` (con `serde_json`, nueva dependencia directa de
  `jupiter-core`; `Cargo.lock` +1 línea), `is_newer_version` (semver con pre-releases),
  `preferred_asset` (instalador `.exe` > portable `.zip`, solo URLs de GitHub https; loopback con
  `JUPITER_UPDATE_API`), `is_trusted_asset_url`, `safe_asset_name`, `sha256_hex`/`verify_digest`
  (con `ring`), `download_asset_to` (streaming con límite 400 MB), `download_latest` (consulta,
  descarga en `<datos>/updates`, verifica el `digest` `sha256:` de GitHub y borra el archivo si no
  coincide), `parse_update_args` (`--apply-update`/`--after`), páginas de progreso y resultado y
  botón **Instalar automáticamente** en la página (5 tests nuevos; total 128). `src/update.rs`:
  hilo de descarga + `UpdateFinishedTask` en el hilo UI, `CloseAfterUpdateTask`, helper
  `apply_update_helper` invocado desde `main.rs` antes de CEF (espera al pid con Win32
  `OpenProcess`/`WaitForSingleObject` o `/proc`, ejecuta `.exe /SILENT /NORESTART` o
  `.cmd/.bat/.ps1/.sh`, escribe `updates/apply.log`) e intercepción de
  `https://jupiter.invalid/update/install` en `client.rs`. `scripts/release-windows.ps1` publica
  con `gh release create` (portable + setup si existe; `-DryRun` validado). **128 tests** (13 bin +
  115 core; +5), release sin warnings, `git diff --check` limpio; smoke con servidor local
  (`JUPITER_UPDATE_API`): release `v9.9.9` con asset `.cmd` y digest válido → descarga en
  `updates/` (SHA-256 coincide), se lanza el helper, la app se cierra y el helper ejecuta el
  `.cmd` tras esperar al pid (marcador creado, `apply.log` «lanzado»); con digest incorrecto → la
  página muestra «el SHA-256 del archivo descargado no coincide con el publicado; descarga
  cancelada», el archivo no queda en disco y la app sigue viva.
  PR #76 (rama `feat/temas-presets-json-gabriel-linux`, 2026-12-22, otra sesión): **presets de
  tema JSON** embebidos (10 presets propios en `assets/themes/presets.json`, `theme_preset` en
  `config.txt`, tarjeta en Ajustes, precedencia `theme.conf` > preset > base); 135 tests
  (13 bin + 122 core).
  PR #77 (rama `feat/instalador-release-v0.1.0-gabriel-windows`, 2026-12-22): **Inno Setup 6.7.3**
  instalado vía winget y `JupiterRust-setup-0.1.0.exe` compilado (137,2 MB, 152,4 s) y probado
  en carpeta temporal (instalación silenciosa por usuario 238 archivos/433,6 MB, exe instalado
  arranca y crea `config.txt`, desinstalador sin restos); **release v0.1.0 publicada** en GitHub
  con setup (143 879 582 B) y portable (197 743 476 B), digests SHA-256 verificados contra los
  archivos locales; smoke real con GitHub en Actualizaciones («Estás al día», 0.1.0 = v0.1.0) y
  en el aplicador nativo («ya tienes la última versión»); análisis de **Madify** añadido a
  `docs/REFERENCIA-YTM-RS.md` y carril 6 (shell Rust + WebView2 del sistema, fuente MIT en
  `Madify-Source`, no se prueba como backend).
  PR #78 (rama `feat/importar-historial-gabriel-windows`, 2026-12-22): **importar historial de
  Chrome, Chromium, Edge, Brave y Firefox**: `crates/jupiter-core/src/history_import.rs` (rutas
  Windows/Linux, base más reciente por navegador, SQLite en solo lectura o copia temporal con
  `-wal`, tablas `urls`/`moz_places`, conversión de timestamps, filtro http/https) +
  `history::{merge_history, import_entries}` + página Historial con panel desplegable y aviso +
  `OPEN_URL` `https://jupiter.invalid/history` + fachada `src/history.rs` con diálogo nativo
  «Elegir archivo…» e intercepción en `client.rs`; `rusqlite` 0.44 con `libsqlite3-sys` bundled
  como dependencia directa de `jupiter-core` (`Cargo.lock` +82 líneas; exe release 9,19 → 10,98
  MB). 7 tests nuevos. **142 tests** (13 bin + 129 core; +7), release sin warnings, `git diff
  --check` limpio; smoke real con bases SQLite de prueba (`node:sqlite`): Chrome importa 2
  visitas nuevas, Firefox 1 nueva + 1 existente, Edge sin base avisa «No se pudo importar: no se
  encontró el historial de Edge en este equipo»; `history.txt` con las 3 visitas y timestamps
  correctos; diálogo «Elegir archivo…» abre con título correcto y `WM_CLOSE` lo cierra; captura
  `docs/capturas/despues-historial-importar-windows.png`.
  PR #79 (rama `feat/doom-offline-gabriel-windows`, 2026-12-22): **Doom offline** como tercer
  juego de la página Juegos: raycaster propio en JS/canvas (DDA de paredes con sombreado y
  bandas de ladrillo, sprites billboard de demonios con z-buffer, minimapa, mira, HUD de
  vida/munición/puntos, 5 demonios con persecución/ataque y línea de visión, disparo con cono y
  cooldown, victoria/derrota, pausa/reinicio, bucle `setTimeout(16)` + `performance.now()` que se
  detiene al salir del juego o con la página oculta). Sin assets ni red; se añaden
  `data-game="doom"`, `#game-doom`, `#doom-canvas`, `#doom-toggle`, `#doom-reset`, `#status-doom`
  y hooks `__jupiterDoom`/`__jupiterGames.show`; descripción de la paleta actualizada a «2048,
  Serpiente y Doom offline». **142 tests** (13 bin + 129 core; test de render ampliado, sin
  cambio de conteo), release sin warnings, `git diff --check` limpio; JS validado con `node`
  (`new Function`); smoke real CDP con esperas dentro de la página (W 500 ms mueve 1.5→2.84 sin
  daño; reset + 2 disparos con 400 ms matan al primer demonio: 100 puntos, 38 de munición, 4
  vivos, vida 100; pausa congela el frame y reanudar vuelve a correr); captura
  `docs/capturas/despues-juegos-doom-windows.png`.
  PR #80 (rama `feat/privacidad-borrar-datos-gabriel-windows`, 2026-12-22): **Privacidad y
  borrado de datos** + **abrir descargas y PDF externo**. `crates/jupiter-core/src/privacy.rs`
  (nuevo: página `https://jupiter.invalid/privacy`, `ClearKind`, `clear_kind_from_url`,
  `is_page_action`, `PrivacyStats`, `render_page`, `page_url`, marcador `clear-cache.flag` y
  `apply_startup_cleanup_in`) y fachada CEF `src/privacy.rs` (borra historial con
  `history::clear`, cookies con `cookie_manager_get_global_manager` + `delete_cookies("", "")`,
  caché con `request_context_get_global_context().clear_http_cache` + marcador, y lista de
  descargas con `downloads::clear_records`; `wrap_delete_cookies_callback!` y
  `wrap_completion_callback!`; `main.rs` aplica la limpieza de caché antes de `CefInitialize`).
  `downloads.rs`: `DownloadAction`/`parse_action`/`is_page_action`, `completed_path`,
  `is_pdf_path`, `open_with_system` (`ShellExecuteW`/`xdg-open`/`open`), `clear_records`,
  botones «Abrir»/«Abrir PDF»/«Abrir carpeta»/«Vaciar lista» y avisos en la página de Descargas
  (`render_page_with_notice`/`page_url_with_notice`); `src/downloads.rs` ejecuta las acciones y
  `client.rs` intercepta `/downloads` y `/downloads/...`. Ajustes suma tarjeta **Privacidad** y
  enlace en el pie; la paleta suma `Privacidad` (`action=privacy`). Páginas internas
  `page_url_with_notice` en el core. 7 tests nuevos. **149 tests** (13 bin + 136 core), release
  sin warnings, `git diff --check` limpio; smoke real CDP con perfil temporal y servidor local:
  página con «2 visitas guardadas», borrar historial (aviso «Historial borrado (4 visitas)» y
  `history.txt` eliminado), cookie `jup=1` borrada (`document.cookie` vacío al volver), descarga
  `informe-doom.pdf` (85 B) con botones «Abrir PDF»/«Abrir carpeta», abrir archivo borrado avisa
  «El archivo ya no existe en disco…», «Vaciar lista» deja estado vacío, borrar caché crea
  `clear-cache.flag` (y «Limpieza pendiente al reiniciar»), «Borrar todo» avisa de los 4, y al
  reiniciar con el mismo perfil desaparecen el marcador y `cef/cache/blob.bin`; capturas
  `docs/capturas/despues-privacidad-borrar-datos-windows.png` y
  `docs/capturas/despues-descargas-abrir-windows.png`.
  PR #81 (rama `feat/reordenar-pestanas-gabriel-windows`, 2026-12-22): **reordenar pestañas**
  con `Ctrl+Mayús+Pág.Arriba` / `Ctrl+Mayús+Pág.Abajo` (`Command::MoveTabLeft`/`MoveTabRight`
  en `crates/jupiter-core/src/shortcuts.rs` + test) y desde la paleta («Mover pestaña a la
  izquierda/derecha», `Action::MoveTabLeft`/`MoveTabRight`, `?action=move-tab-left/right`,
  + tests); `browser::move_active_tab(delta)` intercambia la pestaña activa con su vecina,
  refresca la barra nativa y guarda `session.txt` al instante; en los extremos no hace nada.
  **150 tests** (13 bin + 137 core; +1), release sin warnings, `git diff --check` limpio; smoke
  CDP con 3 pestañas locales: `session.txt` inicial `page,page2,page3 active=2` → `move-tab-left`
  → `page,page3,page2 active=1` → `move-tab-right` → vuelve al orden original → `move-tab-left`
  y captura `docs/capturas/despues-reordenar-pestanas-windows.png`.
  PR #82 (rama `feat/modo-incognito-gabriel-windows`, 2026-12-22): **modo incógnito real**
  con `RequestContext` CEF en memoria. `state.rs`: `Tab.incognito` y
  `AppState.incognito_ctx: Option<RequestContext>`; `engine.rs::attach_view` crea con
  `request_context_create_context` un contexto con `cache_path` vacío y
  `persist_session_cookies=0` compartido por las pestañas privadas y lo pasa a
  `browser_view_create`; `browser.rs`: `open_tab_with`/`open_private_tab`/`tab_is_incognito`,
  `close_tab` suelta el contexto al cerrar la última privada (y no apila las privadas para
  Ctrl+Mayús+T), `session_snapshot` las excluye, `sleep_tick`/`sleep_active` no las duermen a
  disco, `update_tab_title`/`update_tab_url` no escriben historial/marcadores,
  `inject_password_helper` se salta la bóveda en privadas, popups (`on_before_popup` →
  `EngineEvent::NewTabRequested { incognito }`) heredan el modo. `shortcuts.rs`:
  `Command::NewPrivateTab` (Ctrl+Mayús+N) + test; paleta: `Action::PrivateTab` (`?action=private`,
  fila «Nueva pestaña privada»); `native_ui.rs`: marca **◐** en la pestaña, etiqueta «Nueva
  pestaña privada» y tooltip «Pestaña privada (incógnito)». **151 tests** (13 bin + 138 core;
  +1), release sin warnings, `git diff --check` limpio; smoke CDP real con perfil temporal y
  servidor local: `palette?action=private` abre pestaña privada junto a la normal; cookie y
  `localStorage` puestos en una no se ven en la otra (contextos separados); `history.txt` y
  `session.txt` solo registran la normal (la privada visitó `/page2` y `/page` y no aparecen
  nuevas entradas suyas); la cookie privada persiste dentro de su pestaña al navegar; cerrar la
  última privada y abrir otra nueva da `document.cookie` vacío y `localStorage` nulo (contexto
  recreado limpio); captura `docs/capturas/despues-incognito-windows.png`.
  PR #83 (rama `feat/instancia-unica-linux-socket-gabriel-windows`, 2026-12-22): **socket Unix
  para instancia única en Linux/macOS**. `single_instance.rs`: `forward_to_running` y `listen`
  con `std::os::unix::net::{UnixStream, UnixListener}`; `socket_path_for_dir` usa
  `$XDG_RUNTIME_DIR` (o `temp_dir()`) con `jupiter-rs-<fnv1a>.sock` y permisos `0600`;
  `build_payload`/`enqueue_payload` compartidos con Windows (se elimina el socket huérfano al
  arrancar; un socket muerto hace que `UnixStream::connect` falle y el proceso arranca como
  principal); hilo `jupiter-single-instance` con lectura acotada a 64 KB y timeout de 500 ms.
  +1 test (`payload_builder_and_socket_names_are_stable`). **152 tests** (14 bin + 138 core),
  release sin warnings en Windows/MSVC, `git diff --check` limpio; regresión Windows del pipe
  reenviado con `build_payload`/`enqueue_payload`: 2.ª instancia sale en 41 ms y la 1.ª abre
  `Descargas` junto a `Privacidad` y `Nueva pestaña`. La compilación/ejecución en Linux de la
  rama `cfg(unix)` se compiló y pasó los tests en Linux vía CI (PR #88, job Linux x64: 145 core
  + 14 bin OK); falta la prueba en vivo de 2 instancias con GUI en Linux.
  PR #84 (rama `feat/aviso-incognito-nueva-pestana-gabriel-windows`, 2026-12-22): **aviso de
  modo incógnito en la página de nueva pestaña**: `newtab.rs` añade `PRIVATE_CSS`,
  `render_page_with_mode(cfg, brand, incognito)`, `page_url_for_mode` y el banner
  `role="status"` «Modo incógnito · Esta pestaña no guarda historial, cookies ni sesión al
  cerrarla. Las descargas sí se guardan en disco.»; `state.rs` añade
  `new_tab_url_for(incognito)` con la marca `priv`/`normal` en la clave de caché y
  `open_private_tab`/`Action::NewTab`/`newtab::handle_action` (cambio de fondo) lo usan según
  la pestaña sea privada; 2 tests nuevos/ampliados (`newtab_cache_key_tracks_render_inputs` y
  `private_mode_adds_incognito_banner_only_when_requested`). **153 tests** (14 bin + 139 core),
  release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal: de las 2
  pestañas de `palette?action=private`, solo la privada tiene `.private-banner` («MODO
  INCÓGNITO»), la normal no; captura `docs/capturas/despues-incognito-aviso-windows.png`
  (`◐ Nueva pestaña privada` activa con el aviso y `○ Nueva pestaña` normal).
  PR #85 (rama `feat/exportar-importar-ajustes-gabriel-windows`, 2026-12-22): **exportar e
  importar ajustes** desde Ajustes. `crates/jupiter-core/src/settings.rs`: `EXPORT_URL`
  (`https://jupiter.invalid/settings/export`), `IMPORT_URL` (`.../import`), `KNOWN_CONFIG_KEYS`,
  `parse_import_text` (≤32 KB, sin NUL, cada línea `clave=valor`, al menos una clave conocida;
  devuelve `Config` con `config::parse_config`), `write_export_file`, `read_import_file`,
  `render_page_with_notice`/`page_url_with_notice` (aviso escapado) y enlaces «Exportar
  ajustes»/«Importar ajustes» en el pie. Fachada `src/settings.rs`: `prompt_export` (diálogo
  nativo Guardar con ruta por defecto `<Descargas>/jupiter-config.txt`) y `prompt_import`
  (diálogo Abrir), callbacks `SettingsExportDialog`/`SettingsImportDialog` que escriben/leen,
  aplican (`apply_config`), guardan y recargan Ajustes con aviso; `client.rs` intercepta ambas
  URLs antes de la cadena interna. 3 tests nuevos. **156 tests** (14 bin + 142 core), release
  sin warnings, `git diff --check` limpio; smoke CDP real con perfil temporal: pie con los 7
  enlaces (`privacy`, `export`, `import`, `passwords`, `profiles`, `update`, `reset`); desde
  Ajustes, `settings/export` abre el diálogo nativo «Exportar ajustes (config.txt)» (`#32770`)
  y `WM_CLOSE` lo cierra dejando Ajustes y la app viva (6 procesos); `settings/import` abre
  «Importar ajustes (config.txt)» y se cierra igual. Tests puros de ida/vuelta de archivo,
  rechazo de basura/línea inválida/mayor de 32 KB/inexistente y aviso escapado.
  PR #86 (rama `feat/https-only-gabriel-windows`, 2026-12-22): **Solo HTTPS (HTTPS-only)
  opt-in**. `config.rs`: campo `https_only` en `Config` (`https_only=0/1` en `config.txt`) y
  `https_upgrade_url(url, enabled)` puro (cambia `http://` a `https://` solo en hosts públicos;
  respeta `localhost`, `*.localhost`, `*.local`, `::1`, IPv4 loopback/privada/enlace
  local/`0.0.0.0`; conserva ruta, query, puerto y userinfo); `engine.rs::navigate` y
  `client.rs::on_before_browse` aplican la reescritura si `https_only` está activo. Ajustes:
  fila «Solo HTTPS (HTTPS-only)» con Activado/Desactivado (`https_only=1/0`), en
  `KNOWN_CONFIG_KEYS` y en `apply_query_to`. 2 tests nuevos. **158 tests** (14 bin + 144 core),
  release sin warnings, `git diff --check` limpio; smoke CDP con perfil temporal y
  `config.txt` `https_only=1`: `http://127.0.0.1:9457/page` se mantiene en `http://` y carga
  «Smoke Descargas»; `http://example.com/` sube a `https://example.com/` (título «Example
  Domain»); `http://127.0.0.1:9457/page2` sigue en `http://` y carga «Smoke 2».
  PR #87 (rama `feat/accesibilidad-basica-gabriel-windows`, 2026-12-22): **accesibilidad
  básica** en las páginas internas: `page_theme.rs` añade al CSS base
  `:where(a,button,input,select,textarea,summary,[tabindex]):focus-visible{outline:2px solid
  var(--accent-text) !important;outline-offset:2px}` y
  `@media (prefers-reduced-motion: reduce){... animation/transition .01ms, scroll-behavior:auto}`;
  `aria-label` en los buscadores de Historial, Marcadores, Nueva pestaña, Paleta y en el campo
  de allowlist de Escudos (además de `lang="es"` ya presente). +1 test
  (`base_page_css_includes_focus_visible_and_reduced_motion`). **159 tests** (14 bin + 145 core),
  release sin warnings, `git diff --check` limpio; smoke CDP: Historial con
  `aria-label="Buscar en el historial"`, CSS con `:focus-visible` y `prefers-reduced-motion`,
  `lang="es"`; Nueva pestaña con `aria-label="Buscar en la web o escribir una dirección"`.
  PR #88 (rama `feat/ci-github-actions-gabriel-windows`, 2026-12-22): **CI con GitHub Actions**
  (`.github/workflows/ci.yml`): jobs `windows-latest` (`scripts\build.cmd test/build --release
  --locked`) y `ubuntu-latest` (`apt-get install cmake ninja-build gcc g++ clang` +
  `bash scripts/build.sh test/build --release --locked`) en push a `master`, pull request y
  `workflow_dispatch`, con permisos de solo lectura, concurrencia con cancelación, timeout de
  60 min por job y `Swatinem/rust-cache@v2` por SO. Primer run con push rechazado por falta del
  scope `workflow` (Gabriel ejecutó `gh auth refresh -h github.com -s workflow`); tras eso,
  run `51120443838`: Windows pasó y Linux falló con exit 126 por el bit ejecutable de
  `build.sh` (se cambió a `bash scripts/build.sh`); run `51122122689`: **Windows 2m27s y Linux
  4m25s, ambos OK con 145 core + 14 bin tests y build release** (aviso benigno de Node 20
  deprecation en `actions/checkout@v4`). Esto valida además que la rama `cfg(unix)` del PR #83
  compila y pasa tests en Linux. **159 tests** (14 bin + 145 core), release sin warnings,
  `git diff --check` limpio.
  PR #89 (rama `feat/licencia-comunidad-gabriel-windows`, 2026-12-22): **licencia MIT y
  preparación para lanzar `master` a la comunidad**. `LICENSE` (MIT, 2026 Gabriel Molletones),
  `license = "MIT"` y `repository` en `Cargo.toml` y `crates/jupiter-core/Cargo.toml`,
  `THIRD-PARTY-NOTICES.md` (CEF/Chromium BSD-3-Clause + `CREDITS.html`, crates MIT/Apache-2.0/
  MPL-2.0 `adblock`/ISC-Apache `ring`/Unicode-3.0, subconjunto EasyList en `filters.txt` bajo
  CC BY-SA 3.0 / GPLv3 con atribución, `sculta-3d` solo herramienta opcional GPL-3.0 de
  desarrollo), `SECURITY.md` (reporte privado vía GitHub Security Advisories y notas de
  diseño), `CONTRIBUTING.md` con sección de comunidad/licencia/CI, plantillas
  `.github/ISSUE_TEMPLATE/{bug_report,feature_request}.md` + `config.yml` y
  `.github/PULL_REQUEST_TEMPLATE.md`, badges de CI y licencia + secciones «Feedback, errores y
  comunidad» y «Licencia» en el README, y `docs/REFERENCIA-YTM-RS.md` actualizado (ya no dice
  «sin licencia»). Sin cambios de código Rust: **159 tests** (14 bin + 145 core), release sin
  warnings, `git diff --check` limpio.
  PR #90 (rama `feat/release-automatica-gabriel-windows`, 2026-12-22): **workflow de release
  automática** (`.github/workflows/release.yml`): se dispara con tags `v*` o
  `workflow_dispatch` (`tag` opcional, `publish` booleano por defecto `false`), valida que
  `v<Cargo.toml version>` coincida con el tag, ejecuta tests + build release, instala Inno
  Setup 6 con Chocolatey y empaqueta portable `.zip` + instalador `.exe` (falla si no sale el
  instalador), genera `dist\SHA256SUMS.txt` (resumen del job) y sube los 3 archivos como
  artifact (`actions/upload-artifact@v4`, 14 días); si `publish=true` crea la GitHub Release
  con `gh release create <tag> ... --generate-notes` y `GITHUB_TOKEN` (`contents: write`).
  `workflow_dispatch` sin tag ni publish sirve de dry-run. Sin cambios de código Rust:
  **159 tests** (14 bin + 145 core), `git diff --check` limpio; validación dry-run en
  `docs/BENCHMARK.md`.
  PR #91 (rama `release/v0.2.0-gabriel-windows`, 2026-12-22): **versión 0.2.0 y CHANGELOG**:
  `Cargo.toml`, `crates/jupiter-core/Cargo.toml` y `Cargo.lock` pasan a `0.2.0`;
  `installer/jupiter-rs.iss` usa `0.2.0` por defecto; `CHANGELOG.md` con novedades de v0.2.0
  (importar historial, Doom, Privacidad, Descargas, reordenar pestañas, modo incógnito,
  socket Unix, exportar/importar ajustes, Solo HTTPS, accesibilidad, CI, licencia de atribución
  visible JRAL-1.0 (PR #92), release automática) y v0.1.0; badge de release en README. **159 tests** (14 bin + 145 core), build
  release sin warnings con `--locked`, `git diff --check` limpio; el tag `v0.2.0` dispara el
  workflow de release.
  PR #92 (rama `feat/licencia-atribucion-gabriel-windows`, 2026-12-22): **Jupiter Rust
  Attribution License 1.0 (JRAL-1.0)** sustituye a MIT: permite uso comercial y derivados, pero
  obliga a atribución visible a Jupiter Rust / Gabriel Molletones en «Acerca de»/«Créditos»/
  documentación/marketing y a conservar avisos; permiso aparte por escrito para usos sin
  atribución visible. `LICENSE` nuevo (español, 8 secciones), `license-file` en ambos
  `Cargo.toml` (sin `license = "MIT"`), badge y sección de licencia actualizados en README,
  `THIRD-PARTY-NOTICES.md` (terceros sin cambios), `CONTRIBUTING.md` y plantilla de PR,
  `CHANGELOG.md`, `docs/REFERENCIA-YTM-RS.md` y `scripts/package-windows.ps1` (copia `LICENSE` y
  `THIRD-PARTY-NOTICES.md` al portable/instalador). `cargo metadata --locked` muestra
  `license_file`; **159 tests** (14 bin + 145 core), release sin warnings, `git diff --check`
  limpio.
  PR #93 (rama `feat/autoria-citacion-gabriel-windows`, 2026-12-22): **autoría y citación**:
  `AUTHORS.md` (Gabriel Molletones, GitHub y enlace al repo), `CITATION.cff` (CFF 1.2.0 para
  «Cite this repository» de GitHub) y línea de autor en el README. Sin cambios de código Rust:
  **159 tests** (14 bin + 145 core), `git diff --check` limpio.
  PR #94 (rama `docs/release-v0.2.0-gabriel-windows`, 2026-12-22): **docs de la release
  v0.2.0 publicada**: dry-run `51128072629` (14m51s) y release real `51131407741` (6m24s) OK;
  assets `JupiterRust-0.2.0-portable.zip` (198 751 295 B,
  `bc244b82…231c37`), `JupiterRust-setup-0.2.0.exe` (144 636 186 B,
  `af7a18fb…bf0b95`) y `SHA256SUMS.txt` verificados contra los digests de GitHub; README,
  `CHANGELOG.md`, `ESTADO`, `PLAN-EJECUCION`, `PLAN-RAMAS`, `MAPA` y `BENCHMARK` actualizados.
  PR #95 (rama `feat/accesibilidad-barra-nativa-gabriel-windows`, 2026-12-22): **nombres
  accesibles (UIA) en la barra nativa**: `Button::set_accessible_name` en todos los botones
  (Jupiter/orbe, nueva pestaña, atrás/adelante/recargar, marcador, mantener despierta, dormir,
  Memory Saver, Descargas, Escudos, Ajustes, buscar anterior/siguiente/cerrar), en las
  pestañas (`Pestaña activa/dormida: <título> (privada)`) y su botón de cerrar, en los
  marcadores de la barra y en los resultados de búsqueda; los nombres de Memory Saver,
  Descargas, Escudos, marcador y resultados se actualizan dinámicamente. **159 tests** (14 bin +
  145 core), release sin warnings, `git diff --check` limpio; smoke con **UI Automation**
  (Windows): la ventana expone 14 botones con nombre legible (`Atrás (Alt+Izquierda)`,
  `Recargar página (F5 / Ctrl+R)`, `Memory Saver: 0 pestañas dormidas, ~0 MB liberados (abrir
  Ajustes)`, `Descargas: 0 en esta sesión (abrir página de Descargas)`, etc.).
  PR #96 (rama `feat/descargas-pausar-reanudar-cancelar-gabriel-windows`, 2026-12-22):
  **pausar/reanudar/cancelar descargas** desde la página Descargas: `DownloadState::Paused`
  (`Pausada`), acciones `pause`/`resume`/`cancel` en `parse_action`, botones Pausar/Cancelar
  en curso y Reanudar/Cancelar en pausa, `mark_paused`/`mark_canceled` para reflejar el cambio
  al instante, `update_download(..., paused)` con `DownloadItem::is_paused()` y
  `DownloadItemCallback` guardado por id en un `thread_local` de `src/downloads.rs` (hilo UI
  de CEF) y liberado al terminar/interrumpir/cancelar. **160 tests** (14 bin + 146 core),
  release sin warnings, `git diff --check` limpio; smoke real con servidor HTTP local lento
  (24 MB) y CDP: pausada sin crecer (5 570 560 → 5 570 560 B), reanudada crece (→ 9 043 968 B),
  cancelada deja estado `CANCELADA` sin botones de pausa y borra el archivo parcial.
  PR #98 (rama `feat/i18n-es-en-ru-gabriel-windows`, 2026-12-22): **i18n escalable con
  español, inglés y ruso**: `crates/jupiter-core/src/i18n.rs` (`Lang`, `LANGUAGES`,
  `match_locale`/`resolve` por variantes, `system_locale`, `t`/`tf` con cascada, `active`/
  `set_active`), catálogos `locales/{es,en,ru}.txt` con test de paridad de claves y
  placeholders, `Config.language` (`language=auto|es|en|ru`), selector en Ajustes y
  `native_ui::refresh_language()` al cambiar idioma; traducidos barra nativa completa (UIA),
  menú contextual, página de Ajustes (incluidos avisos de exportar/importar) y página de
  Descargas con sus avisos/tooltips. **167 tests** (14 bin + 153 core), release sin warnings,
  `git diff --check` limpio; smoke con CDP + UI Automation: Ajustes/Descargas en inglés y ruso
  (`Settings`/`Настройки`, `Downloads`/`Загрузки`) y barra UIA en inglés (`Back (Alt+Left)`,
  `Reload page (F5 / Ctrl+R)`, `Memory Saver: 0 sleeping tabs…`) y ruso; `config.txt` guarda
  `language=`. Guía y cobertura en [`docs/I18N.md`](docs/I18N.md).
  PR #100 (rama `feat/i18n-fase2-newtab-paleta-gabriel-windows`, 2026-12-22): **i18n fase 2:
  Nueva pestaña y Paleta** en es/en/ru. `newtab.rs` traduce título, banner privado, buscador,
  accesos, reloj (locale de fecha y tooltip de segundos), Pomodoro (modos, estados y avisos),
  sonidos, clima (códigos, errores, máx/mín, idioma del geocoding) y pie (fondo, atajos);
  `palette.rs` traduce cabecera, buscador, grupos, las 16 acciones (etiquetas/descripciones),
  pills (Actual/Dormida), estado vacío, ayuda de teclado y la fila dinámica «Abrir/Buscar» con
  su contador; `page_theme.rs` añade `accent_label`/`background_label` (usadas también en
  Ajustes). Los textos de JavaScript viajan en `window.__JUPITER_I18N` (`i18n::js_bundle` /
  `js_string`, con escape de `<`, `>`, `&`); tests que comprueban que todas las claves JS y de
  acciones existen en los tres catálogos. **172 tests** (14 bin + 158 core), release sin
  warnings, `git diff --check` limpio; smoke real con perfil temporal y CDP: Nueva pestaña en
  inglés (`New tab`, `Browser in Rust · fast and light`, `Focus 25`, `Start`, `Rain`, `OLED
  black`) y ruso (`Новая вкладка`, `Браузер на Rust · быстрый и лёгкий`, `Фокус 25`, `Начать`,
  `Дождь`, `Вторник, 22 декабря 2026 г.`), con `pomo-start`/`sound-status`/tooltip del reloj
  traducidos por el JS.
  PR #101 (rama `feat/menu-ajustes-barra-gabriel-windows`, 2026-12-22): **barra tipo Brave,
  menú principal ☰ y Ajustes con barra lateral y buscador**. `native_ui.rs`: franja de
  pestañas de 42 px, separador de 6 px, barra de herramientas de 58 px con padding 14/7 y
  spacing 8; botón ☰ (`Icon::Menu`) que abre un `MenuModel` nativo (`Window::show_menu`) con
  acciones traducidas (Nueva pestaña, privada, Historial, Marcadores, Descargas, Contraseñas,
  Perfiles, Escudos, Actualizaciones, Buscar, Imprimir…, Configuración, Acerca de, Salir)
  ejecutadas vía `DeferredMenuAction`; `browser::print_active()`. `settings.rs` (core): layout
  con sidebar (Inicio, Apariencia, Navegación, Memory Saver, Escudos, Privacidad, Idioma),
  buscador que filtra `.row`/`.theme-card`, sección activa, `render_page_with_section`/
  `page_url_with_section`/`normalize_section`, JS que añade `#view=<sección>` a las acciones,
  y `src/settings.rs` recuerda la sección (`LAST_VIEW`) al aplicar cambios; claves i18n
  nuevas en es/en/ru. **173 tests** (14 bin + 159 core), release sin warnings, `git diff
  --check` limpio; smoke CDP: sidebar y sección activa, cambio a Idioma + clic en English
  recarga en `Settings`/`Language` (sección `idioma` recordada), búsqueda `https` deja solo
  Escudos, `zzzz` muestra «Sin resultados», vuelta a `Ajustes`/`Inicio`; capturas revisadas de
  barra, menú ☰ y Ajustes.
  PR #102 (rama `feat/barra-i18n-fase3-gabriel-windows`, 2026-12-22): **barra más cuidada** y
  **i18n fase 3**. En la barra: separación entre pestañas (42 px) y toolbar (58 px) con
  **7 px de fondo + línea divisoria de 1 px** (`0xFF1B2238`), toolbar con
  `inside_border_horizontal_spacing 16` e `inside_border_vertical_spacing 8`, pestañas con
  spacing 4 y padding lateral 12. i18n: `privacy.rs` (página de Privacidad, contadores, caché
  pendiente, avisos de borrado de historial/cookies/caché/descargas en `src/privacy.rs`),
  `shields_page.rs` (página de Escudos completa: sitio actual, resumen global, filtros de
  página, allowlist, categorías de bloqueo traducidas `shields.cat_*` y estados),
  `history.rs` (cabecera/contadores, búsqueda, panel de importación, vacío y JS con locale de
  fecha) y `bookmarks.rs` (cabecera/contadores, importación HTML, pista, vacío y JS); claves
  `privacy.*`, `shields.*`, `history.*`, `bookmarks.*` en es/en/ru y tests de render en los
  tres idiomas. **176 tests** (14 bin + 162 core), release sin warnings, `git diff --check`
  limpio. Pendiente i18n fase 4: Contraseñas, Perfiles, Actualizaciones y Juegos.
  PR #112 (rama `feat/codecs-followup-fallback-gabriel-windows`, 2026-12-22): **seguimiento de
  códecs/DRM** con [`docs/CODECS.md`](docs/CODECS.md) (estado actual, WebView2/Edge, propuesta
  CEF #3559 de decoders del sistema, builds de CEF de terceros con códecs, compilación propia,
  licencias y rutina de revisión) y **fallback «Abrir en el navegador del sistema»** en el menú
  ☰ (`menu.open_system`; `browser::open_active_in_system` usa `open_with_system` con la URL
  activa) para webs que necesitan H.264/AAC o DRM. Claves es/en/ru; **176 tests**,
  release sin warnings, `git diff --check` limpio; la paridad i18n cubre la clave nueva.
  PR #113 (rama `feat/i18n-perfiles-reddit-gabriel-windows`, 2026-12-22): **Perfiles** traducido
  a es/en/ru (página completa: subtítulo con activo, tarjeta de perfiles, badge Activo, ruta,
  botones Usar/Renombrar/Eliminar con confirmaciones, formulario de crear y pista; más avisos
  de crear/renombrar/eliminar/cambiar y errores internos vía `apply_query_lang`/`*_lang`);
  textos nuevos en `docs/LANZAMIENTO.md` para **Reddit** (inglés, con consejos de reglas) y
  **Facebook** (español) + checklist de seguridad/ramas. **177 tests** (14 bin + 163 core),
  release sin warnings, `git diff --check` limpio.
  PR #114 (rama `feat/i18n-contrasenas-gabriel-windows`, 2026-12-22): **Contraseñas** traducido
  a es/en/ru: página (subtítulos por estado de la bóveda, crear/desbloquear, barra
  desbloqueada, añadir contraseña, guardadas, entrada con Mostrar/Copiar/Eliminar, pistas),
  JS con `window.__JUPITER_I18N` (validación de longitud/coincidencia del maestro, Copiada,
  Mostrar/Ocultar), avisos de acciones (`apply_action_lang`), errores de
  `create_lang`/`unlock_lang`/`add_lang`/`remove_lang`/`parse_csv_lang`/`import_csv_*_lang`,
  y avisos/diálogo/filtros de importación en `src/passwords.rs`. Claves `passwords.*` en
  es/en/ru y test de render JS en inglés/ruso. **178 tests** (14 bin + 164 core), release sin
  warnings, `git diff --check` limpio. Pendiente i18n fase 4: Actualizaciones y Juegos.
  PR #115 (rama `feat/i18n-actualizaciones-juegos-gabriel-windows`, 2026-12-22): cierra la
  **i18n fase 4** con **Actualizaciones** y **Juegos** en es/en/ru. Actualizaciones: página
  (cabecera, tarjetas, pista, enlaces), JS vía `js_bundle` (buscar/consultar/resultados,
  descarga/instalar, SHA-256/certutil, errores de red), páginas de progreso y resultado,
  avisos del aplicador nativo en `src/update.rs` y errores de dominio con `parse_release_lang`/
  `download_latest_lang`. Juegos: cabecera, pestañas, tarjetas de 2048/Serpiente/Doom, pistas,
  botones, estados y texto del canvas vía `games.*`/`games.js.*` + `js_bundle`. Claves
  `update.*` y `games.*` en los tres catálogos y tests de render en inglés/ruso. **180 tests**
  (14 bin + 166 core), release sin warnings, `git diff --check` limpio.
- **Extensiones de Chrome**: 🔒 imposible en CEF 158 (API eliminada en Chromium M128); ver
  [Compatibilidad y motores](#compatibilidad-y-motores).
- **H.264/AAC** (decisión pendiente) y **WebView2** como alternativa Windows si pesa más la
  compatibilidad que la portabilidad: la PoC medida en `experiments/webview2-windows` aporta
  H.264/AAC y AV1/VP9 hardware con arranque/empaquetado mucho menores, pero de momento usa más
  procesos/RAM en reposo y ~75 % más CPU en 4K que CEF; no se promociona.
