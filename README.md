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
> [Hoja de ruta](docs/ROADMAP.md)

Novedades por versión: [`CHANGELOG.md`](CHANGELOG.md). **Autor:**
[Gabriel Molletones](https://github.com/gabrielmolletones19-star)
([@gabrielmolletones19-star](https://github.com/gabrielmolletones19-star)) — ver
[`AUTHORS.md`](AUTHORS.md) y [`CITATION.cff`](CITATION.cff) para citar o dar crédito.

Jupiter Rust es un navegador de escritorio para **Windows y Linux** con **interfaz nativa en
Rust** (widgets CEF Views) sobre el motor **CEF/Chromium**: sin React, sin Electron, sin Node en
la barra, sin servidor HTTP local y sin capa IPC para la UI. Identidad visual sobria y cálida
(tema **Tierra** con acento **Óxido** por defecto, superficies planas y sin brillos). Objetivo:
buen rendimiento (RAM/CPU/GPU), adblock (incluido YouTube) e i18n es/en/ru.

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

**Estado y cómo se trabaja**: foto actual en [`docs/ESTADO.md`](docs/ESTADO.md); hoja de ruta
en [`docs/ROADMAP.md`](docs/ROADMAP.md); reglas para contribuir/agentes en
[`CONTRIBUTING.md`](CONTRIBUTING.md) y [`AGENTS.md`](AGENTS.md). Las mediciones están en
[`docs/BENCHMARK.md`](docs/BENCHMARK.md).

**Cómo se hizo**: proyecto personal desarrollado en gran parte con asistencia intensiva de IA,
con revisión humana, pruebas unitarias, `clippy -D warnings`, CI Windows/Linux y mediciones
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
anteriores están en [`docs/capturas/`](docs/capturas) y en el
[histórico de benchmark](docs/historial/BENCHMARK-2026-12.md).

## ¿Quieres ayudar?

- **Probar**: sigue la [guía de pruebas beta](docs/TESTING.md) (10–15 min) y cuéntanos tu
  experiencia en [Discussions](https://github.com/gabrielmolletones19-star/jupiter-rs/discussions)
  o abre un [issue](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/new/choose).
  Necesitamos sobre todo testers en Windows 10/11 y Linux X11/Wayland.
- **Contribuir**: busca etiquetas `good first issue` / `help wanted`: empaquetado Linux
  (#126), Wayland/VA-API (#107), accesibilidad (#109), arrastrar pestañas (#108), tests, i18n y
  documentación. Empieza por [`CONTRIBUTING.md`](CONTRIBUTING.md) y [`AGENTS.md`](AGENTS.md).
- **Difundir**: comparte la release con quien pueda probarla; los límites están avisados arriba.

## Qué hace hoy

- **Interfaz nativa 100 % Rust** (`src/native_ui.rs`): pestañas, barra con atrás/adelante/
  recargar, campo de direcciones con autocompletado, Escudos, Memory Saver, Descargas, menú ☰
  y búsqueda en página. Sin renderer fijo para la UI: cada clic llama directo a la lógica en Rust.
- **Pestañas, sesión y atajos**: crear/cerrar/reordenar (Ctrl+Mayús+Pág.Arriba/Abajo o paleta),
  popups a pestaña nueva, reabrir cerrada (`Ctrl+Mayús+T`), zoom por página, sesión persistente
  autoguardada en `session.txt` y arranque con las pestañas de fondo **dormidas** (solo carga la
  activa). Atajos completos: `Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+R`/`F5`, `Ctrl+Tab`, `Alt+←/→`,
  `Ctrl+H`, `Ctrl+D`, `Ctrl+Mayús+O`, `Ctrl+Mayús+B`, `Ctrl+K`, `Ctrl+F`, `Ctrl+,`, `F11`,
  `F12`/`Ctrl+Mayús+I`/`Ctrl+Mayús+J` (DevTools), `Ctrl+Mayús+N` (incógnito).
- **Escudos y privacidad**: `adblock-rust` con EasyList/EasyPrivacy/uBO + bloqueo de YouTube,
  contadores por sitio y tipo, allowlist, filtros cosméticos, scriptlets, avisos de cookies,
  popup nativo de Escudos, página completa, **Solo HTTPS** opt-in, página **Privacidad** para
  borrar historial/cookies/caché/lista de descargas, **modo incógnito real** (`RequestContext` en
  memoria con aviso en la nueva pestaña) y fallback «Abrir en el navegador del sistema».
- **Memory Saver v3**: pestañas inactivas a `paging.bin` (gzip único) con snapshot de
  formularios/scroll (sin contraseñas), destrucción del renderer, `sleep_never` por dominio,
  audio-aware, LRU por presión de RAM, indicador nativo `◌ N · ~X MB`.
- **Descargas nativas**: guardado automático en `~/Downloads`, nombres saneados/únicos, página
  `Descargas`, pausar/reanudar/cancelar, abrir/abrir PDF con visor externo/carpeta, vaciar lista.
- **Datos y migración**: historial (`Ctrl+H`), marcadores y barra de marcadores, importar
  historial de Chrome/Edge/Brave/Firefox (SQLite), importar marcadores HTML, **bóveda local de
  contraseñas AES-256-GCM** con autollenado/guardado y CSV, **perfiles múltiples**, perfil
  aislado y modo portable, instancia única (named pipe Windows / socket Unix).
- **Páginas internas**: Nueva pestaña con widgets (reloj, Pomodoro, sonidos Web Audio, accesos,
  fondos, clima opt-in), Ajustes con sidebar/buscador y 10 temas con miniaturas, Paleta `Ctrl+K`,
  Historial, Marcadores, Descargas, Contraseñas, Perfiles, Privacidad, Escudos, Actualizaciones
  y Juegos offline (2048, Serpiente y Doom raycaster). Todo en HTML/CSS/JS autocontenido `data:`,
  sin servidor local.
- **Idiomas**: español, inglés y ruso (`language=auto|es|en|ru`, auto-detección de variantes del
  locale del SO); guía en [`docs/I18N.md`](docs/I18N.md).
- **Distribución**: instalador Inno Setup y portable Windows, `.tar.gz` + `.deb` + `.rpm` +
  `.desktop` Linux, releases automáticas por tag `v*` con checksums, página **Actualizaciones** y aplicador
  nativo (descarga, verifica SHA-256 y aplica) con `updates/apply.log`.
- **DevTools y CDP**: DevTools integrado (`F12`, inspeccionar elemento) y CDP **opt-in** solo
  con `JUPITER_CDP_PORT>0` (apagado por defecto).
- **Extras**: `theme.conf` personalizado, icono propio 3D, manifest `SegmentHeap`, ventana
  redimensionable/minimizable, DWM oscuro/cálido, modo GUI sin consola en Windows.

## Rendimiento medido (resumen)

Cifras propias en release; detalle, metodología y comparativas en
[`docs/BENCHMARK.md`](docs/BENCHMARK.md). No mezclar máquinas/SO/contextos.

| Escenario | Procesos | RAM | CPU (de un núcleo) |
|---|---:|---:|---:|
| **Windows/Victus** · CEF reposo, 1 pestaña | 5 | 307 MiB WS (198 privada) | 0,02 (0,14 % total) |
| **Windows/Victus** · CEF 3 pestañas, 2 dormidas | 5 | 306 MiB WS (MSv2) / 324 MiB (MSv3) | ~0 |
| **Windows/Victus** · CEF YouTube 4K60 AV1 (HW) | 7 | 1289 MiB WS | 0,23–0,25 |
| **Windows/Victus** · WebView2 PoC reposo (alternativa) | 7 | 327 MiB WS | 0,02 (0,19 % total) |
| **Windows/Victus** · WebView2 PoC YouTube 4K60 AV1 | 8 | 1103 MiB WS | 0,42 (+~75 %) |
| **Linux/X270** · CEF reposo (display real) | 8 | 423 MiB PSS | 0,7 % |
| **Linux/X270** · CEF YouTube 1080p60 VP9 / AV1 | 8 | 1146 / 1058 MiB PSS | 123,6 % / 162,6 % |
| **Linux/X270** · WebKitGTK PoC reposo (Xvfb) | 3 | 186 MiB PSS | 3,6 % |
| **Linux/X270** · WebKitGTK PoC 1080p60 H.264+VA-API | 4 | 953 MiB PSS | 159,1 % |

- Arranque Windows: CEF ~1663 ms vs WebView2 PoC ~608 ms. Distribución: exe ~7 MB + runtime CEF
  ~435 MB vs WebView2 409 KB + runtime Edge del sistema.
- **Memory Saver** reduce ~40–113 MiB al dormir 2 de 3 pestañas según SO; el arranque con 4
  pestañas (1 activa + 3 dormidas) queda en 5 procs / 278 MiB WS vs 8 / 477 MiB todas despiertas.
- **Lectura**: con CEF el reposo ya está cerca del suelo (~300 MiB WS en Windows, ~423 MiB PSS en
  Linux). El peso restante en YouTube es la propia web (JS/DOM + búfer MSE) y, en esta Skylake,
  la falta de VA-API para VP9/AV1. Las alternativas de motor se midieron y ninguna pasa la puerta
  de sustitución ([`docs/EXPERIMENTOS.md`](docs/EXPERIMENTOS.md)).

## Compatibilidad y motores

- **CEF 158 oficial**: VP9/AV1/VP8, Opus/Vorbis y MP3 con decodificación por hardware cuando la
  GPU lo permite. **No** trae H.264/AAC/HEVC ni DRM/Widevine; los PDF se abren con el visor
  externo; las extensiones de Chrome no se pueden cargar (API eliminada en Chromium M128).
- **Fallback**: menú ☰ → «Abrir en el navegador del sistema» para webs que necesiten
  H.264/AAC/DRM. Seguimiento y alternativas (WebView2/Edge, builds con códecs, decodificadores
  del sistema, reproductor propio) en [`docs/CODECS.md`](docs/CODECS.md).
- **Motores alternativos medidos** (sin merge a `master`): WebView2 (Windows: códecs/DRM, exe
  409 KB, pero más RAM/CPU en reposo y en 4K), WebKitGTK (Linux: gran ahorro en reposo y 1080p con
  H.264+VA-API, pero sin EME/DRM y con UI nueva), wry/Tauri (shell ligero sin intercepción de red
  ni DRM) y Servo (laboratorio congelado: sin MSE/YouTube). Tabla y veredictos en
  [`docs/EXPERIMENTOS.md`](docs/EXPERIMENTOS.md). Ninguno pasa la puerta actual (≥30 % menos
  RAM/PSS y procesos que CEF, CPU/1080p no peor y paridad funcional).
- **Identificación como Google Chrome**: se completan `Sec-CH-UA`/`navigator.userAgentData` y el
  UA para webs como WhatsApp/Meta (fallo CEF #23, ver [`docs/CEF-FALLOS.md`](docs/CEF-FALLOS.md)).

## Compilar y ejecutar

**Windows** (Rust MSVC, VS Build Tools 2022 con C++, CMake y Ninja; ver `scripts/build.cmd`):

```powershell
scripts\build.cmd build --release
.\target\release\jupiter-rs.exe
```

**Linux** (Rust, cmake, ninja, gcc/clang):

```bash
bash scripts/build.sh build --release
LD_LIBRARY_PATH=target/release ./target/release/jupiter-rs
```

La primera compilación descarga CEF 158.1.1 (~1 GB descomprimido) y compila el wrapper C++:
~5–6 min; después, segundos. En Windows, cierra la app antes de recompilar en release (bloquea el
`.exe`). Para llevar el ejecutable a otra PC hay que copiar el runtime de CEF de
`target/release/` (`libcef.dll`, `chrome_elf.dll`, `*.pak`, `icudtl.dat`, `locales/`, etc.) o usar
los scripts de empaquetado.

**Release Linux** (`scripts/package-linux.sh` genera `.tar.gz`, `.deb` y `.rpm`):

```bash
sha256sum -c SHA256SUMS-linux.txt
tar -xzf JupiterRust-0.2.3-linux-x64.tar.gz
cd JupiterRust-0.2.3-linux-x64
./jupiter-rs.sh          # fija LD_LIBRARY_PATH y ejecuta ./jupiter-rs
```

Incluye el runtime CEF y `portable.txt` (datos en `./data` junto al ejecutable; bórralo para usar
`~/.local/share/JupiterRust`). Dependencias de sistema habituales de GTK 3/Chromium (en
Debian/Ubuntu: `libgtk-3-0 libnss3 libasound2 libgbm1 libx11-6 libxcomposite1 libxdamage1
libxrandr2 libatk-bridge2.0-0 libcups2 libpango-1.0-0 libcairo2 libxkbcommon0 libatspi2.0-0`).
El `.deb` instala en `/usr/lib/jupiter-rs`, crea `/usr/bin/jupiter-rs`, `.desktop`, icono y
documentación: `sudo apt install ./JupiterRust-0.2.3-linux-x64.deb`.

El `.rpm` se genera solo si `rpmbuild` está instalado (`sudo dnf install rpm-build` en Fedora,
`sudo zypper install rpm-build` en openSUSE; `--no-rpm` lo omite) y contiene el mismo árbol que
el `.deb`: `sudo dnf install ./JupiterRust-0.2.3-linux-x64.rpm` en Fedora o
`sudo zypper install ./JupiterRust-0.2.3-linux-x64.rpm` en openSUSE. Las dependencias de sistema
son las mismas librerías de GTK 3/Chromium que en Debian (`rpm` las resuelve por sonames: en
Fedora `gtk3 nss alsa-lib mesa-libgbm libX11 libxcb libXcomposite libXdamage libXrandr libXfixes
at-spi2-atk cups-libs pango cairo libxkbcommon dbus-libs expat fontconfig freetype libdrm libpng
systemd-libs nspr`; en openSUSE sus equivalentes `libgtk-3-0`, `libnss3`, `libasound2`, etc.).
No se publica AppImage: el sandbox de CEF/Chromium (`chrome-sandbox` con SUID o user namespaces)
no encaja con el montaje FUSE de solo lectura de AppImage (habría que usar `--no-sandbox`),
depende de FUSE/`libfuse2` (ausente por defecto en Ubuntu 24.04+ y Fedora) y el `.tar.gz`
portable ya cubre ejecutar sin instalar.

`build.rs` fuerza en Linux que `libcef.so` sea el primer `DT_NEEDED` (antes que `libc.so.6`); si
no, CEF 158 aborta al arrancar con «close symbol missing» cuando una dependencia nativa como
`ring` adelanta `-lc` (CI lo comprueba con `readelf`).

## Estructura

```
jupiter-rs/
├─ Cargo.toml                 workspace + binario jupiter-rs (solo cef + jupiter-core)
├─ crates/jupiter-core/       núcleo puro sin CEF/UI (config, páginas, Escudos, descargas, i18n…)
│  ├─ locales/{es,en,ru}.txt  catálogos i18n
│  └─ resources/filters.txt   lista básica de respaldo de Escudos
├─ src/                       binario: app, engine, browser, client, native_ui, state, fachadas
├─ scripts/                   build, package (Linux/Windows), release, bench, verify
├─ installer/jupiter-rs.iss   instalador Inno Setup 6
├─ assets/                    icono (Sculta/PNG/ICO/RGBA) y .desktop
├─ docs/                      ESTADO, ROADMAP, MAPA, BENCHMARK, EXPERIMENTOS, CODECS, …
│  └─ historial/              documentos y bitácoras congelados
└─ .github/workflows/         CI (Windows + Linux) y release automática (tags v*)
```

Mapa de módulos y cobertura funcional detallados: [`docs/MAPA.md`](docs/MAPA.md).

## Tests, CI y verificación

- **Verificación local**: `bash scripts/verify.sh` ejecuta tests `--release --locked`, clippy
  `-D warnings`, `git diff --check`, comprueba enlaces internos de la documentación y compara el
  número de tests con [`docs/ESTADO.md`](docs/ESTADO.md). Requiere `cargo` en el `PATH`
  (`export PATH="$HOME/.cargo/bin:$PATH"` si hace falta).
- **CI** (`.github/workflows/ci.yml`): en cada push a `master`, PR y manualmente, jobs
  **Windows MSVC** y **Linux x64** con tests, build release y clippy en Linux; Linux verifica con
  `readelf` que `libcef.so` precede a `libc.so.6`.
- **Release automática** (`.github/workflows/release.yml`): tags `v*` o `workflow_dispatch`
  (`publish=false` = dry-run). Valida el tag contra `Cargo.toml`, pasa tests y build, instala
  Inno Setup 6, empaqueta portable + instalador + `.tar.gz` + `.deb` + `.rpm` (instala el paquete
  `rpm` para `rpmbuild`), genera checksums y publica
  la release. Los scripts manuales `scripts/package-windows.ps1`, `scripts/package-linux.sh` y
  `scripts/release-windows.ps1` siguen disponibles. Nota: el release workflow usa
  `cache-targets: false` porque la caché de `target` borraba `libcef.dll` al empaquetar.
- **Pruebas de UI**: en Xvfb aislado o contra Jupiter con CDP opt-in
  (`JUPITER_CDP_PORT=9222`); nunca sobre ventanas reales del escritorio. Guía de smoke y
  medición en el histórico de benchmark y `docs/TESTING.md`.

## Limitaciones conocidas

- H.264/AAC/HEVC y DRM/Widevine/PlayReady no están en CEF oficial (issue
  [#106](https://github.com/gabrielmolletones19-star/jupiter-rs/issues/106), `docs/CODECS.md`).
- Extensiones de Chrome imposibles en CEF 158; PDF con visor externo del sistema.
- Arrastrar pestañas con ratón pendiente (#108); accesibilidad con lector de pantalla real
  pendiente (#109); GUI Linux validada en Xvfb, falta escritorio real X11/Wayland/VA-API (#107).
- Instalador y ejecutable Windows sin firma de código (#105); `.rpm` Linux añadido pero pendiente
  de probar en Fedora/openSUSE limpios; AppImage descartado por sandbox/FUSE de CEF (#126).
- Sin sincronización entre dispositivos; modo incógnito no es una ventana separada.
- Mica en Windows: DWM acepta los atributos pero las vistas CEF Views son opacas (`mica=0`).

## Documentación

- [`docs/ESTADO.md`](docs/ESTADO.md) — foto actual del proyecto, decisiones y límites.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — único backlog vivo (Ahora / Siguiente / Después).
- [`docs/MAPA.md`](docs/MAPA.md) — módulos y cobertura funcional.
- [`docs/BENCHMARK.md`](docs/BENCHMARK.md) — mediciones vigentes y cómo medir.
- [`docs/EXPERIMENTOS.md`](docs/EXPERIMENTOS.md) — WebView2, WebKitGTK, wry/Tauri, Servo, flags CEF.
- [`docs/CODECS.md`](docs/CODECS.md) — códecs, DRM y alternativas.
- [`docs/CEF-FALLOS.md`](docs/CEF-FALLOS.md) — fallos CEF/cef-rs resueltos (#1–#23).
- [`docs/TESTING.md`](docs/TESTING.md) — cómo probar la beta y reportar.
- [`docs/I18N.md`](docs/I18N.md) — idiomas y catálogos.
- [`CONTRIBUTING.md`](CONTRIBUTING.md), [`AGENTS.md`](AGENTS.md) — cómo contribuir / trabajar con agentes.
- [`docs/historial/`](docs/historial/) — bitácoras y documentos congelados (no fuente de verdad).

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
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). El runtime **CEF/Chromium** tiene licencias
propias (BSD-3-Clause y terceros; se conserva `CREDITS.html`); las dependencias Rust de
`Cargo.lock` son mayoritariamente MIT OR Apache-2.0 (con `adblock` MPL-2.0, `ring`/`rustls`
ISC/Apache-2.0, datos Unicode-3.0); `resources/filters.txt` deriva de EasyList (CC BY-SA 3.0 /
GPLv3). Al enviar un PR aceptas que tu aporte se publique bajo JRAL-1.0.
