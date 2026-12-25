> **Archivo histórico (congelado 2026-12-25).** No es fuente de verdad ni guía de trabajo actual.
> Documentos vivos: [`AGENTS.md`](../../AGENTS.md), [`docs/ESTADO.md`](../ESTADO.md) y
> [`docs/ROADMAP.md`](../ROADMAP.md). Los enlaces relativos de este archivo corresponden al
> momento de archivarse y pueden no resolver desde esta carpeta.

# Plan de ramas y laboratorio — Jupiter Rust

> Documento vivo de organización. Actualizado: 2026-12-21.
> Objetivo: **bajar RAM/CPU/GPU sin perder compatibilidad para usuario promedio**, con
> experimentos aislados que puedan crecer sin frenar ni romper la línea principal.
> **Plan de ejecución, bitácora y checklist de recuperación: [`docs/PLAN-EJECUCION.md`](PLAN-EJECUCION.md)**.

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
6. **No tocar** otros proyectos ajenos a este repositorio ni ventanas reales del escritorio.
   Pruebas de UI solo en Xvfb aislado o contra Jupiter vía CDP; nunca controlar ventanas del
   escritorio real.
7. **Nada de binarios/secretos** en el repo; CEF/Servo se descargan al compilar.
8. **Documentación viva**: al cerrar un bloque se actualizan `README.md`, `docs/ESTADO.md`,
   `docs/MAPA.md` y `docs/BENCHMARK.md` (y `CONTRIBUTING.md` si cambian reglas/contratos).

## 2. Mapa de ramas y PRs (2026-12-19)

> **Limpieza 2026-12-22**: se activó `delete_branch_on_merge` y se borraron en GitHub las 104
> ramas de PRs mergeados; en el remoto solo quedan `master` y las 5 ramas `experiments/*`
> (trabajo no fusionado). Las ramas locales ya mergeadas también se podaron.

| Rama | Tipo | Estado | Qué contiene / siguiente paso |
|---|---|---|---|
| `feat/accesibilidad-auditoria-gabriel-windows` | feature | issue #109 (2026-12-23, sin PR aún) | Auditoría UIA de la UI nativa (issue #109): barra de búsqueda oculta fuera del árbol UIA y con foco al abrir, etiquetas/icono del popup de Escudos no enfocables, foco en la primera acción del popup y retorno con Esc, nombres accesibles localizados de sugerencias con estado, botones ocultos no enfocables, helpers puros y 2 tests nuevos, títulos/filtros de diálogos nativos y `sleeping_title` i18n; **185 tests** (17 bin + 168 core), release sin avisos, smoke UIA (es/en). Pendiente: rol/estado CEF no expuesto, lector de pantalla real. |
| `docs/experimentos-pendientes-gabriel-windows` | docs | PR #137 (2026-12-23) | `docs/EXPERIMENTOS.md` (seguimiento de ramas `experiments/*` y subagentes), enlace en README y test de `status_buttons`; 183 tests. |
| `feat/escudos-popup-compacto-botones-estado-gabriel-windows` | feature | PR #136 (2026-12-23) | Popup de Escudos compacto (344 px, tarjeta de stats, enlaces fantasma) y `status_buttons=auto|always|never` para ocultar Memory Saver/Descargas vacíos con opción en Ajustes → Navegación; 182 tests. |
| `feat/escudos-popup-gabriel-windows` | feature | PR #135 (2026-12-23) | Popup/overlay nativo de Escudos bajo el botón (resumen del sitio, desglose, global, activar/desactivar sitio/global, ver página completa, reiniciar); Esc y toggle lo cierran; 181 tests + verificación UIA/PrintWindow. |
| `feat/barra-nativa-rework-gabriel-windows` | feature | PR #134 (2026-12-23) | Rework de barra nativa: sin engranaje duplicado ni orbe en pestañas, 38+1+46 px, iconos fantasma cálidos, contadores compactos, caption DWM cálido; 181 tests + captura PrintWindow. |
| `fix/pantalla-completa-html-gabriel-windows` | fix | PR #133 (2026-12-23) | Pantalla completa HTML/YouTube: `on_fullscreen_mode_change` → oculta UI nativa y pone la ventana en pantalla completa; restaura al salir; 181 tests + smoke CDP. |
| `feat/visual-zen-rustico-fase2-gabriel-windows` | feature | PR #132 (2026-12-23) | Pase visual Zen rústico fase 2: barra/menú con colores cálidos en `native_ui.rs` y páginas internas restantes con superficies planas y botones sólidos; 181 tests. |
| `feat/visual-zen-rustico-gabriel-windows` | feature | PR #131 (2026-12-23) | Pase visual Zen rústico fase 1: defaults `rust`/`tierra`, CSS plano cálido en páginas internas (Nueva pestaña, Ajustes, Paleta, Descargas, Juegos), capturas nuevas y copy «interfaz en Rust sobre CEF/Chromium»; 181 tests. |
| `feat/i18n-actualizaciones-juegos-gabriel-windows` | feature | PR #115 (2026-12-22) | Cierra i18n fase 4: Actualizaciones (página, JS, avisos del aplicador y errores) y Juegos (2048/Serpiente/Doom) en es/en/ru; 180 tests. |
| `feat/i18n-contrasenas-gabriel-windows` | feature | PR #114 (2026-12-22) | Contraseñas en es/en/ru (`passwords.*`: página, JS, avisos, errores y diálogo de importación); 178 tests. |
| `feat/i18n-perfiles-reddit-gabriel-windows` | feature | PR #113 (2026-12-22) | Perfiles en es/en/ru (`profiles.*`, `apply_query_lang`/`*_lang`) y textos de Reddit/Facebook en `docs/LANZAMIENTO.md`; 177 tests. |
| `feat/codecs-followup-fallback-gabriel-windows` | feature | PR #112 (2026-12-22) | `docs/CODECS.md` (seguimiento de H.264/AAC/DRM y alternativas free) y «Abrir en el navegador del sistema» en el menú ☰ (`menu.open_system`, `browser::open_active_in_system`); 176 tests. |
| `docs/codigo-conducta-gabriel-windows` | docs | PR #111 (2026-12-22) | `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1) enlazado en README/CONTRIBUTING; documentada la seguridad de comunidad activada (reporte privado de vulnerabilidades, Dependabot alerts/security updates, secret scanning/push protection, security policy); Code scanning pendiente. |
| `docs/lanzamiento-beta-gabriel-windows` | docs | PR #110 (2026-12-22) | Aviso SmartScreen y enlace a Discussions en README, config.yml con Discussions, `docs/LANZAMIENTO.md` (checklist + textos LinkedIn/X/amigos); issues #104–#109 y discusión #103 creados. |
| `feat/barra-i18n-fase3-gabriel-windows` | feature | PR #102 (2026-12-22) | Barra con 7 px + línea divisoria de 1 px entre pestañas y toolbar; i18n fase 3 (Privacidad, Escudos, Historial, Marcadores y avisos de borrado); 176 tests. |
| `feat/menu-ajustes-barra-gabriel-windows` | feature | PR #101 (2026-12-22) | UI tipo Brave: barra pestañas/toolbar con aire, menú ☰ (`MenuModel` nativo + acciones con `DeferredMenuAction`), Ajustes con sidebar/buscador/secciones y persistencia `#view=…`; claves i18n; 173 tests; smoke CDP + capturas. |
| `feat/i18n-fase2-newtab-paleta-gabriel-windows` | feature | PR #100 (2026-12-22) | i18n fase 2: Nueva pestaña y Paleta en es/en/ru (HTML + JS vía `window.__JUPITER_I18N`), etiquetas de acentos/fondos traducidas, tests de claves JS/acciones; 172 tests; smoke CDP de Nueva pestaña en inglés y ruso. |
| `feat/identificacion-chrome-whatsapp-gabriel-windows` | feature | PR #99 (2026-12-22) | Identificación como Google Chrome para WhatsApp/Meta: reescritura de `Sec-CH-UA`/`Sec-CH-UA-Full-Version-List` en `on_before_resource_load` y override temprano de `navigator.userAgentData` en `on_context_created`; smoke con eco de cabeceras y pantalla de login de WhatsApp Web; 167 tests. |
| `feat/i18n-es-en-ru-gabriel-windows` | feature | PR #98 (2026-12-22) | i18n escalable es/en/ru: motor `i18n.rs` + catálogos `locales/*.txt` con paridad testeada, `match_locale`/`resolve` por variantes del SO, `language=auto|es|en|ru` y selector en Ajustes, refresco de barra nativa; traducidos barra, menú contextual, Ajustes y Descargas; `docs/I18N.md`; 167 tests; smoke CDP+UIA en/ru/es. |
| `docs/bienvenida-colaboradores-gabriel-windows` | docs | PR #97 (2026-12-22) | Corrige el tono de mantenimiento del PR #94: puerta abierta a Yeison (`@Omegaiso`, colaborador con write) y Tarek (`@tbarreto`) como amigos del proyecto bienvenidos a aportar; `CONTRIBUTING`, `CODEOWNERS`, `MAPA` y `AUTHORS`. Sin código Rust. |
| `feat/descargas-pausar-reanudar-cancelar-gabriel-windows` | feature | PR #96 (2026-12-22) | Descargas: pausar/reanudar/cancelar desde la página (`DownloadState::Paused`, `DownloadAction::{Pause,Resume,Cancel}`, `DownloadItemCallback` CEF por id en thread_local, `update_download(..., paused)`, `mark_paused`/`mark_canceled`, botones Pausar/Cancelar y Reanudar/Cancelar, tooltip con pausadas); 160 tests; smoke CDP con descarga lenta real (pausa congela, reanudar crece, cancelar borra parcial). |
| `feat/accesibilidad-barra-nativa-gabriel-windows` | feature | PR #95 (2026-12-22) | Nombres accesibles UIA (`set_accessible_name`) en botones nativos, pestañas/cerrar, marcadores y resultados dinámicos; smoke UIA 14 botones; 159 tests; GPU HW confirmada en Victus (CDP SystemInfo ANGLE D3D11 AMD). |
| `feat/autoria-citacion-gabriel-windows` | docs | PR #93 (2026-12-22) | `AUTHORS.md`, `CITATION.cff` (CFF 1.2.0) y línea de autor en README; sin código Rust (159 tests). |
| `feat/licencia-atribucion-gabriel-windows` | feature/docs | PR #92 (2026-12-22) | Jupiter Rust Attribution License 1.0 (JRAL-1.0): permite comercial/derivados con atribución visible obligatoria; `LICENSE`, `license-file` en Cargo.toml, README/badge/secciones, THIRD-PARTY-NOTICES, CONTRIBUTING, PR template, CHANGELOG, REFERENCIA y `package-windows.ps1` copia LICENSE+THIRD-PARTY-NOTICES; 159 tests; licencia personalizada no OSI/SPDX. |
| `release/v0.2.0-gabriel-windows` | release | PR #91 (2026-12-22) | Versión **0.2.0** (`Cargo.toml`, `crates/jupiter-core/Cargo.toml`, `Cargo.lock`, `installer/jupiter-rs.iss`), `CHANGELOG.md` con v0.2.0/v0.1.0 y badge de release; 159 tests; tag `v0.2.0` dispara release automática. |
| `feat/release-automatica-gabriel-windows` | feature/docs | PR #90 (2026-12-22) | Workflow de release automática (`.github/workflows/release.yml`): tags `v*`/`workflow_dispatch`, validación de tag, tests + build, Inno Setup 6, portable+instalador, `SHA256SUMS.txt`, artifact y publicación con `gh release create --generate-notes`; README con capturas y sección de release; sin código Rust (159 tests); dry-run/v0.2.0 pendientes. |
| `feat/licencia-comunidad-gabriel-windows` | feature/docs | PR #89 (2026-12-22) | Licencia MIT (`LICENSE`, `license`/`repository` en ambos Cargo.toml, `THIRD-PARTY-NOTICES.md`), `SECURITY.md`, plantillas de issues/PR en `.github/`, badges CI/MIT y secciones de feedback/licencia en README, sección de comunidad en `CONTRIBUTING.md`, `REFERENCIA-YTM-RS.md` actualizado; sin código Rust (159 tests); `master` listo para feedback vía Issues. |
| `feat/ci-github-actions-gabriel-windows` | feature | PR #88 (2026-12-22) | CI con GitHub Actions (`.github/workflows/ci.yml`): Windows MSVC y Linux x64 con tests y build release, caché por SO, concurrencia y timeout 60 min; run `51122122689` OK en ambos (Windows 2m27s, Linux 4m25s; 145+14 tests y build limpio); valida `cfg(unix)` del PR #83 en Linux; 159 tests en local. |
| `feat/accesibilidad-basica-gabriel-windows` | feature | PR #87 (2026-12-22) | Accesibilidad básica en páginas internas: `focus-visible` global, `prefers-reduced-motion` y `aria-label` en buscadores (Historial, Marcadores, Nueva pestaña, Paleta) y allowlist de Escudos; +1 test; **159 tests** (14 bin + 145 core); smoke CDP de etiquetas/CSS. |
| `feat/https-only-gabriel-windows` | feature | PR #86 (2026-12-22) | Solo HTTPS opt-in (`Config::https_only`, `https_upgrade_url` puro, reescritura en `engine::navigate` y `client::on_before_browse`, toggle en Escudos, `https_only=1/0` en `config.txt` y `KNOWN_CONFIG_KEYS`); 2 tests nuevos; **158 tests** (14 bin + 144 core); smoke CDP (`http://example.com`→https, `127.0.0.1` sigue http). |
| `feat/exportar-importar-ajustes-gabriel-windows` | feature | PR #85 (2026-12-22) | Exportar/importar ajustes con diálogos nativos Guardar/Abrir (`EXPORT_URL`/`IMPORT_URL`, `parse_import_text` ≤32 KB/claves conocidas, `write_export_file`/`read_import_file`, aviso escapado y recarga de Ajustes); 3 tests nuevos; **156 tests** (14 bin + 142 core); smoke CDP con diálogos `#32770` que abren/cierran. |
| `feat/aviso-incognito-nueva-pestana-gabriel-windows` | feature | PR #84 (2026-12-22) | Aviso «Modo incógnito» en la página de nueva pestaña privada (`newtab::render_page_with_mode`/`page_url_for_mode`, `state::new_tab_url_for(incognito)` con caché `priv`/`normal`, `open_private_tab`/`Action::NewTab`/cambio de fondo); 2 tests nuevos/ampliados; **153 tests** (14 bin + 139 core); smoke CDP (solo la privada muestra `.private-banner`) y captura `despues-incognito-aviso-windows.png`. |
| `feat/instancia-unica-linux-socket-gabriel-windows` | feature | PR #83 (2026-12-22) | Socket Unix para instancia única en Linux/macOS (`UnixListener`/`UnixStream`, socket `jupiter-rs-<fnv1a>.sock` en `$XDG_RUNTIME_DIR` o temporal con permisos `0600`, `build_payload`/`enqueue_payload` compartidos, socket huérfano eliminado al arrancar); +1 test; **152 tests** (14 bin + 138 core); regresión Windows del pipe OK (41 ms); `cfg(unix)` pendiente de validar en Linux; CI bloqueado por scope `workflow`. |
| `feat/modo-incognito-gabriel-windows` | feature | PR #82 (2026-12-22) | Modo incógnito real con `RequestContext` CEF en memoria (`Tab.incognito`, `AppState.incognito_ctx`), compartido entre pestañas privadas y soltado al cerrar la última; sin historial/sesión/marcadores/Memory Saver/contraseñas; popups privados; `Ctrl+Mayús+N` (`Command::NewPrivateTab`) y paleta (`Action::PrivateTab`, `?action=private`); marca `◐`, etiqueta «Nueva pestaña privada» y tooltip; **151 tests** (13 bin + 138 core; +1), smoke CDP real (aislamiento y contexto limpio al reabrir) y captura `despues-incognito-windows.png`. |
| `feat/reordenar-pestanas-gabriel-windows` | feature | PR #81 (2026-12-22) | Reordenar pestañas con `Ctrl+Mayús+Pág.Arriba/Abajo` (`MoveTabLeft`/`MoveTabRight` en `shortcuts.rs`) y comandos «Mover pestaña a la izquierda/derecha» en la paleta; `browser::move_active_tab` + `refresh_tabs()` + `session.txt` inmediato; **150 tests** (13 bin + 137 core; +1); smoke CDP con 3 pestañas y captura `despues-reordenar-pestanas-windows.png`. Pendiente: arrastrar con ratón. |
| `feat/privacidad-borrar-datos-gabriel-windows` | feature | PR #80 (2026-12-22) | Privacidad/borrar datos (`privacy.rs` + fachada CEF): página `https://jupiter.invalid/privacy` en Ajustes y paleta; borra historial, cookies CEF, caché (en caliente + `clear-cache.flag` antes de CEF al arrancar) y lista de descargas, con «Borrar todo»; Descargas con `Abrir`/`Abrir PDF` externo/`Abrir carpeta`/`Vaciar lista` (`DownloadAction`, `completed_path`, `is_pdf_path`, `open_with_system`, avisos); **149 tests** (13 bin + 136 core; +7); smoke CDP real con servidor local y capturas `despues-privacidad-borrar-datos-windows.png` / `despues-descargas-abrir-windows.png`. |
| `feat/doom-offline-gabriel-windows` | feature | PR #79 (2026-12-22) | Doom offline en Juegos (raycaster propio en canvas, mapa 16×16, 5 demonios con IA, disparo con línea de visión, HUD, minimapa, pausa/reinicio, hooks `__jupiterDoom`); paleta «2048, Serpiente y Doom offline»; **142 tests** (sin cambio de conteo); smoke CDP y captura `despues-juegos-doom-windows.png`. |
| `feat/importar-historial-gabriel-windows` | feature | PR #78 (2026-12-22) | Importar historial de Chrome/Chromium/Edge/Brave/Firefox (SQLite con `rusqlite` bundled, copia temp con `-wal`, `urls`/`moz_places`, fusión por URL, panel en Historial + diálogo nativo «Elegir archivo…», `OPEN_URL` `/history`); 7 tests nuevos; **142 tests** (13 bin + 129 core); smoke real con `node:sqlite` y captura `despues-historial-importar-windows.png`. |
| `feat/instalador-release-v0.1.0-gabriel-windows` | release/docs | PR #77 (2026-12-22) | Inno Setup 6.7.3 instalado vía winget, `JupiterRust-setup-0.1.0.exe` compilado (137,2 MB) y probado en carpeta temporal, release `v0.1.0` publicada con setup + portable (digests SHA-256 verificados) y Madify documentado en `REFERENCIA-YTM-RS.md`/carril 6; sin cambios de código Rust (135 tests). |
| `feat/temas-presets-json-gabriel-linux` | feature | PR #76 (código `0530be1`, 2026-12-22) | Presets de tema JSON embebidos (10 propios, `theme_preset`, Ajustes, precedencia `theme.conf` > preset > base); 135 tests (122 core + 13 bin). |
| `feat/aplicador-actualizaciones-gabriel-windows` | feature | PR #75 (2026-12-21) | Aplicador nativo de actualizaciones (parseo con `serde_json`, semver, asset de GitHub, descarga streaming + SHA-256 con `ring` + verificación de `digest`, `--apply-update`/`--after` antes de CEF, páginas de progreso/resultado, botón «Instalar automáticamente») y `scripts/release-windows.ps1`; +5 tests; **128 tests** (13 bin + 115 core); smoke local good/bad con `JUPITER_UPDATE_API`. |
| `feat/autollenado-contrasenas-gabriel-windows` | feature | PR #74 (2026-12-21) | Autollenado y guardado de contraseñas en webs: `login_helper_script` por host/subdominio, captura de `submit` por canal consola `__JUPITER_PW_SAVE__`, `EngineBackend::inject_password_helper` en `on_load_end`, `save_from_login`; +2 tests; **123 tests** (13 bin + 110 core); smoke real con servidor local y CDP. |
| `feat/perfiles-multiples-gabriel-windows` | feature | PR #73 (2026-12-21) | Perfiles múltiples (`profiles.rs` + fachada CEF): `profiles.txt`, Principal en base y resto en `<base>/profiles/<id>`, crear/renombrar/eliminar/cambiar con reinicio automático, página `Perfiles`, `Action::Profiles` y enlace en Ajustes, `html::percent_decode`/`parse_query` compartidos; +6 tests; **121 tests** (13 bin + 108 core); smoke CDP real y captura `despues-perfiles-windows.png`. |
| `feat/gestor-contrasenas-local-gabriel-windows` | feature | PR #72 (2026-12-21) | Bóveda local cifrada de contraseñas (`passwords.rs` + fachada CEF): AES-256-GCM + PBKDF2-HMAC-SHA256 210 000 (`ring`), `vault.bin`, crear/desbloquear/bloquear, añadir/eliminar/ver/copiar, importar CSV Chrome/Edge/Firefox por diálogo nativo, `Action::Passwords` en paleta y enlace en Ajustes; +8 tests; **115 tests** (13 bin + 102 core); smoke CDP completo y captura `despues-contrasenas-windows.png`. |
| `feat/importar-marcadores-html-gabriel-windows` | feature | PR #71 (2026-12-21) | Importar marcadores HTML Netscape/Chromium (Chrome/Edge/Firefox) con diálogo nativo CEF (`run_file_dialog`), parser/fusión puros en `jupiter-core/src/bookmarks.rs` (+4 tests), aviso de importados/omitidos; **107 tests** (13 bin + 94 core); release sin warnings; captura `despues-marcadores-importar-windows.png`. |
| `docs/cobertura-usuario-promedio-gabriel-windows` | docs | PR #70 (2026-12-21) | Medición honesta de «navegador para usuario promedio» (~65 %) en `docs/MAPA.md` §2.3 y pasos A–E. |
| `feat/actualizaciones-github-gabriel-windows` | feature | PR #69 (2026-12-21) | Página de Actualizaciones (`jupiter-core/src/update.rs` + fachada `src/update.rs`, acción `updates` en paleta, enlace en pie de Ajustes, `https://jupiter.invalid/update` en `on_before_browse`): consulta GitHub Releases al abrirse/pulsar, semver con pre-releases, notas/tamaño/SHA-256/enlace al instalador o portable, solo URLs GitHub https; manifest `PerMonitorV2`; **103 tests** (13 bin + 90 core); release sin warnings; smoke CDP real 404 + mock v0.2.0; captura `despues-actualizaciones-windows.png`. |
| `feat/empaquetado-portable-instalador-gabriel-windows` | feature | PR #68 (2026-12-21) | `scripts/package-windows.ps1` + `installer/jupiter-rs.iss`: portable `.zip` (188,2 MB / 428,5 MB) validado, payload e instalador Inno Setup listo (ISCC no instalado aquí); `/dist` ignorado; **100 tests**. |
| `feat/reabrir-pestana-cerrada-gabriel-windows` | feature | PR #67 (código `aeaa61f`, 2026-12-21) | Ctrl+Mayús+T (`Command::ReopenClosedTab`), pila `closed_tabs` de 16 (`ClosedTab { url, keep_awake }`, `push_closed_tab`), `reopen_closed_tab()` reabre activa; **100 tests** (13 bin + 87 core); release sin warnings. |
| `fix/barra-titulo-sin-texto-gabriel-windows` | fix | PR #65 (2026-12-21) | `set_window_title("")` en `on_window_created`: barra de título sin texto (logo + — □ ✕), título solo en la pestaña; **98 tests**; release sin warnings; captura `despues-barra-sin-titulo-windows.png`. |
| `fix/click-pestana-cierra-navegador-gabriel-windows` | fix | PR #64 (código `08809cb`, 2026-12-21) | `ActionButton::on_button_pressed` encola `DeferredAction` por `post_task(ThreadId::UI)` (evita destruir el botón pulsado en su evento: fallo CEF Views #22); título de ventana fijo `Jupiter Rust` sin duplicar la pestaña; **98 tests**; release sin warnings; smoke con pulsos directos al HWND. |
| `feat/theme-conf-gabriel-windows` | feature | PR #63 (código `7465a42`, 2026-12-21) | `theme.conf` opcional (`accent`, `accent_2`, `accent_text`, `bg` `#RRGGBB`) con `ThemeOverride`/`parse_theme_override`/`theme_css_for`/`ui_accent` y derivación de tonos; integrado en `config::load`, `page_start_config`, `native_ui` y nota en Ajustes; **98 tests** (12 bin + 86 core); release sin warnings; smoke visual. |
| `fix/ventana-redimensionable-gabriel-windows` | fix | PR #62 (código `0af8d90`, 2026-12-21) | `MainWindowDelegate` con `can_resize`/`can_maximize`/`can_minimize` → 1; arregla ventana sin `WS_THICKFRAME`/min/max (fallo cef-rs #21); **96 tests**; release sin warnings; captura `despues-ventana-botones-windows.png`. |
| `master` | estable | merge de #8-#92 + docs (incluye PR #76 presets JSON, PR #77 instalador Inno Setup + release v0.1.0, PR #78 importar historial, PR #79 Doom offline, PR #80 privacidad/borrar datos + abrir descargas/PDF externo, PR #81 reordenar pestañas, PR #82 modo incógnito, PR #83 socket Unix de instancia única, PR #84 aviso de incógnito en nueva pestaña, PR #85 exportar/importar ajustes, PR #86 Solo HTTPS opt-in, PR #87 accesibilidad básica, PR #88 CI GitHub Actions Windows+Linux, PR #89 comunidad, PR #90 release automática, PR #91 versión 0.2.0 + CHANGELOG, PR #92 licencia de atribución visible JRAL-1.0 y S0-S5 en `experiments/servo-shell` congelado en laboratorio) | CEF + UI Rust completa + `jupiter-core` compartido; **versión 0.2.0**; **159 tests** (14 bin + 145 core) OK en Windows/MSVC y Linux x64 (CI); release sin warnings; **licencia JRAL-1.0 (atribución visible obligatoria) + comunidad + CI + release automática**; tag `v0.2.0` publica la release; faltan prueba GUI del socket Unix en Linux, arrastrar pestañas y firma. Servo S5: no promocionar. |
| `feat/instancia-unica-urls-gabriel-windows` | feature | PR #61 (código `b0565a9`, 2026-12-21) | `src/single_instance.rs`: named pipe por perfil (`fnv1a` de `data_dir`), forwarding en `main` antes de CEF, servidor Windows en hilo, cola `PENDING` + `FlushPending`, `focus_window()`; URLs de `argv` y de 2.ª instancia; no-op de forwarding en no-Windows; **96 tests** (12 bin + 84 core); release sin warnings; smoke real 2.ª/3.ª instancia y cierre 0 procesos. |
| `feat/perfil-portable-gabriel-windows` | feature | PR #60 (código `4de0b9c`, 2026-12-21) | `config::data_dir()` portable (`portable.txt` → `<exe>/data`) con `resolve_data_dir` puro y `OnceLock`; perfil CEF en `<datos>/cef` (`cache_path`/`root_cache_path`, `persist_session_cookies=1`); **95 tests** (11 bin + 84 core); release sin warnings; smoke normal/portable y cierre 0 procesos. |
| `feat/logo-visible-gabriel-windows` | feature | PR #59 (código `2791349`, 2026-12-21) | Logo 3D embebido (`icon-32.rgba`/`icon-64.rgba`) en el botón de nueva pestaña, `Window::set_window_icon` y `WM_SETICON` con `ExtractIconExW` en Windows; `premultiply_rgba` puro con test; **94 tests**; release sin warnings; captura real con logo en titlebar, barra y taskbar. |
| `feat/build-windows-icono-segmentheap-gabriel-windows` | feature | PR #58 (código `3776a31`, 2026-12-21) | `build.rs` con `winresource 0.1.34`: icono 3D propio (`assets/icon.ico`, diseñado con Sculta), `ProductName`/`FileDescription` y manifest `SegmentHeap`; `windows_subsystem = "windows"`; medición WS 706→680,5 MiB / privada 444,5→415,5 MiB tras picos; **94 tests**; release sin warnings; ideas de ytm-rs en `docs/REFERENCIA-YTM-RS.md`. |
| `feat/clima-opcional-inicio-gabriel-windows` | feature | PR #57 (código `dd3731f`, 2026-12-21) | Clima opcional en el inicio: `Config::{weather_enabled,weather_place}` (`clean_place`), tarjeta Clima en Ajustes (toggle + ciudad), widget `Clima` con Open-Meteo solo si está activado (desactivado sin widget ni red), clave de caché ampliada, tests nuevos y captura real; **94 tests** (11 bin + 83 core); release sin warnings; smoke real Madrid 7° parcialmente nublado. |
| `perf/newtab-url-cache-gabriel-windows` | feature | PR #56 (código `b08c29c`, 2026-12-21) | `AppState::newtab_url` + `newtab_cache_key` puro (`search_engine|page_theme|accent`) cachean `state::new_tab_url`; `html::data_url` con tabla hex y reserva 3× (`0,907` → `0,061 ms` por 30 KB); `client.rs` usa `new_tab_url()`; **91 tests** (11 bin + 80 core); release sin warnings; medición de arranque/reposo en BENCHMARK. |
| `feat/chrome-ostentoso-gabriel-windows` | feature | PR #52 (código `9bfae4c`, 2026-12-21) | Barra nativa más ostentosa: orbe 26×26 con gradiente, pestaña activa pill tintada con acento, chips oscuros, address bar más ancho, sugerencias tintadas y DWM alineado; 90 tests (10 bin + 80 core); captura `despues-barra-ostentosa-windows.png`. |
| `feat/engine-frame-nav-gabriel-windows` | feature | PR #55 (código `b931ecc`, 2026-12-21) | `client.rs::on_before_browse` resuelve el `tab_id` con `tab_id_for_browser` y las acciones internas de paleta/nueva pestaña/Ajustes/Escudos navegan con `engine::backend().navigate` (sin `frame.load_url` directo); **90 tests** (10 bin + 80 core); release sin warnings; smoke real Windows/Victus con URL interna de Escudos y `Alt+F4` (0 procesos). |
| `feat/engine-window-gabriel-windows` | feature | PR #54 (código `03b434d`, 2026-12-21) | `EngineBackend`: `create_main_window()`, `set_window_title(title)` y `quit()`; `CefBackend` crea la ventana principal (`MainWindowDelegate`/UI nativa/sesión), actualiza el título y sale del bucle de mensajes; `browser.rs`/`client.rs` delegan; `FakeBackend` con `CreateMainWindow`/`SetWindowTitle`/`Quit`; **90 tests** (10 bin + 80 core); release sin warnings; smoke real Windows/Victus con Ctrl+T y Alt+F4 (0 procesos restantes). |
| `feat/engine-lifecycle-gabriel-windows` | feature | PR #53 (código `45b622c`, 2026-12-21) | `EngineBackend`: `attach_view(tab_id, url)`, `show_view(tab_id)`, `detach_view(tab_id)` y `close_all_views() -> usize`; `CefBackend` encapsula crear/adjuntar `BrowserView`, visibilidad, cierre de renderer al dormir/cerrar y cierre de todos los navegadores; `browser.rs` delega y conserva estado/historial/Memory Saver/salida; `FakeBackend` con `AttachView`/`ShowView`/`DetachView`/`CloseAllViews`; **90 tests** (10 bin + 80 core); release sin warnings; smoke real Windows/Victus con Ctrl+T/Ctrl+W y perfil temporal. |
| `feat/fase8a-widgets-temas-gabriel-linux` | feature | PR #8 mergeado | Inicio con widgets, 5 acentos, 4 fondos y Mica experimental. |
| `feat/devtools-gabriel-linux` | feature | PR #9 mergeado | F12 / Ctrl+Mayús+I/J, «Inspeccionar elemento», `DevToolsClient`, fix CEF Views #15, CDP opt-in (`JUPITER_CDP_PORT`). |
| `feat/juegos-offline-gabriel-linux` | feature | PR #10 mergeado | 2048 y Serpiente offline en `games.rs`; acción Juegos en `Ctrl+K`. |
| `docs/plan-ramas-servo` | docs | PR #11 mergeado | Este plan, MAPA/ESTADO/README. |
| `feat/memory-saver-v3-gabriel-linux` | feature | PR #12 mergeado | `sleep_never`, `paging.bin` único, snapshot formularios/scroll, indicador `◌ N · ~X MB`. |
| `feat/descargas-gabriel-linux` | feature | PR #13 mergeado | Descargas nativas en `~/Downloads` sin diálogo, nombre saneado/único, botón `↓ N`, página `Descargas` (`Ctrl+K`), fallos CEF #18–#19. |
| `feat/engine-backend-gabriel-linux` | feature | PR #15 mergeado | Primer slice de `EngineBackend` + `CefBackend` (`src/engine.rs`), navegación/foco/zoom/búsqueda/snapshot migrados; 75 tests. |
| `feat/engine-events-gabriel-linux` | feature | PR #16 mergeado | Eventos neutrales (`EngineEvent`/`EngineEventSink`/`CoreEventSink`), callbacks de `client.rs` migrados; 77 tests. |
| `feat/core-compartido-gabriel-linux` | feature | PR #17 mergeado | Crate `crates/jupiter-core` (workspace, `config`+`page_state` puros sin CEF); `jupiter-rs` depende por path; 77 tests (66+11). |
| `experiments/servo-shell` | experimento | S0–S5 ✅ (sin merge) | `1558324` en origin: **S5 evaluación/puerta** → se queda en laboratorio, **no promocionar** (MSE/YouTube, APIs web, VA-API eliminado, audio solo sink nulo, sin chrome/descargas); `s5/REPORT.md`; congelado a la espera de releases de Servo |
| `experiments/webview2-windows` | experimento | ✅ medida, sin merge ni promoción (`c8e0f45`) | PoC `jupiter-webview2-poc` (409 KB, `webview2-com 0.39.1` + `windows 0.62.2`, runtime Edge 159): nueva pestaña 7 procs/327 MiB WS/159 priv vs CEF 5/307/198; 4K60 AV1 8/1103/844/0,42 núcleo vs CEF 7/1289/1147/0,24; H.264/AAC y AV1/VP9 HW; arranque 608 vs 1663 ms; falla la puerta de RAM/procesos → laboratorio Windows / modo ligero opcional. |
| `experiments/cef-flags-gabriel-linux` | experimento | medido, sin merge | `9cc7431`: benchmark flags CEF (SitePerProcess off / renderer limit=2 / combo) contra baseline; ninguno promocionado, `app.rs` intacto. |
| `feat/core-normalize-engine-gabriel-linux` | feature | PR #18 mergeado | `normalize_search_engine` público en `jupiter-core` (+ asserts); 77 tests. |
| `feat/temas-presets-json-gabriel-linux` | ✅ PR #76 mergeado | `presets.json` embebido (10 presets propios), `theme_preset` en `config.txt`, tarjeta en Ajustes, precedencia `theme.conf` > preset > base; 135 tests |
| `feat/...` #8–#76 | mergeadas | se pueden borrar en remoto cuando se quiera |

> No hay subagentes en curso (2026-12-22). La rama `experiments/servo-shell` está en
> origin en `1558324` (S5 evaluación/puerta: **se queda en laboratorio, no promocionar**);
> el worktree `/tmp/opencode/wt-servo2` conserva el `target/` compilado con
> GStreamer+WebGL+WebGPU (~6,9 GiB). En `master`: CEF + `jupiter-core`, PR #76 presets JSON,
> PR #77 instalador + release v0.1.0, PR #78 importar historial, PR #79 Doom offline y PR #80
> privacidad/borrar datos + abrir descargas/PDF externo, PR #81 reordenar pestañas, PR #82
> modo incógnito real, PR #83 socket Unix de instancia única, PR #84 aviso de incógnito en la
> nueva pestaña, PR #85 exportar/importar ajustes, PR #86 Solo HTTPS opt-in, PR #87
> accesibilidad básica, PR #88 CI GitHub Actions Windows+Linux y PR #89 licencia MIT +
> comunidad (159 tests, run `51122122689` OK en ambos); `master` listo para feedback vía
> Issues; próximos focos: firma de código + publicación automática de releases, H.264/AAC,
> prueba GUI del socket Unix en Linux, arrastrar pestañas e i18n/CI clippy.
| `feat/core-paginas-compartidas-gabriel-windows` | feature | PR #22 mergeado | `jupiter-core`: `page_theme`, `history`, `bookmarks` y `html` (`data_url`); `page_start`/`brand(tag)` parametrizables, render con `Config` + etiqueta de motor y fachadas CEF en `src/`; **82 tests** (53+29). |
| `feat/core-shields-gabriel-windows` | feature | PR #24 mergeado | `jupiter-core`: `shields` + `resources/filters.txt`; reexport `crate::shields`; `adblock`/`base64`/`ureq` en core; sin cambios de API; **82 tests** (49 bin + 33 core). |
| `feat/core-games-gabriel-windows` | feature | PR #26 mergeado | `jupiter-core`: `games` (2048/Serpiente); `render_page`/`page_url` con `Config` + `brand_tag`; fachada CEF en `src/games.rs`; **83 tests** (47 bin + 36 core). |
| `feat/core-palette-gabriel-windows` | feature | PR #28 mergeado (2026-12-21) | `jupiter-core`: `palette` (Ctrl+K, `d6e7e73`); `render_page`/`page_url` con `Config` y pestañas; fachada CEF en `src/palette.rs`; **84 tests** (44 bin + 40 core). |
| `feat/engine-devtools-gabriel-windows` | feature | PR #30 mergeado (`c9032bf`, 2026-12-21) | `EngineBackend`: `show_dev_tools`/`toggle_dev_tools` (`38a0a0a`), helper `tab_id_for_browser`, `browser.rs`/`client.rs` migrados, `FakeBackend` con `ShowDevTools`/`ToggleDevTools`; **84 tests** (44 bin + 40 core); sin smoke en vivo. |
| `feat/core-memory-gabriel-windows` | feature | PR #32 mergeado (`0e3d54f`, 2026-12-21) | `jupiter-core`: `memory` (RAM disponible, PSS, indicador, LRU) movido a `crates/jupiter-core/src/memory.rs` (`c0490bf`) y reexportado en `src/main.rs`; sin CEF/UI ni dependencias nuevas; **84 tests** (41 bin + 43 core); docs actualizadas. |
| `feat/core-downloads-gabriel-windows` | feature | PR #34 mergeado (`c53c3f4`, `a71a01e`, 2026-12-21) | `jupiter-core`: `downloads` (descargas nativas, carpeta Descargas, nombre saneado/único, página `Descargas`, estado/indicador/tooltip) movido a `crates/jupiter-core/src/downloads.rs` con `render_page(records, dir, &Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF en `src/downloads.rs`; 3 tests movidos + 1 puro de tema/marca; retirado `page_start` sin uso de la fachada CEF; **85 tests** (38 bin + 47 core); docs actualizadas. |
| `feat/core-newtab-gabriel-windows` | feature | PR #36 mergeado (`c1f5ad0`, `4b2b040`, 2026-12-21) | `jupiter-core`: `newtab` (inicio con widgets, reloj, Pomodoro, sonidos, accesos, fondos, buscador) movido a `crates/jupiter-core/src/newtab.rs` con `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)` y fachada CEF en `src/newtab.rs`; `apply_action_to` puro y `handle_action` en la fachada; 4 tests puros movidos + 1 de marca parametrizable; retirado `search_icon` sin uso de `src/page_theme.rs`; **86 tests** (34 bin + 52 core); docs actualizadas; sin merge. |
| `feat/core-settings-gabriel-windows` | feature | PR #38 mergeado (`126b993`, `d67c2e5`, 2026-12-21) | `jupiter-core`: `settings` (página Ajustes `Ctrl+,`: Memory Saver/`sleep_never`, buscador, barra de marcadores, Apariencia con acentos/fondos/Mica, Escudos y reset) movido a `crates/jupiter-core/src/settings.rs` (`pub mod settings;`, entre `page_theme` y `shields`) con `render_page(&Config, brand_tag)`/`page_url(&Config, brand_tag)`, `apply_query_to` puro y fachada CEF en `src/settings.rs`; 4 tests puros movidos + 1 de marca parametrizable; retirados `ACCENTS`/`BACKGROUNDS` sin uso de `src/page_theme.rs`; **87 tests** (final 25 bin + 62 core); docs actualizadas. |
| `feat/core-autocomplete-gabriel-windows` | feature | PR #40 mergeado (`2e191ea`, `13e4907`, 2026-12-21) | `jupiter-core`: `autocomplete` (sugerencias de la barra: historial + marcadores, ★, dedupe y límite) movido a `crates/jupiter-core/src/autocomplete.rs` (`pub mod autocomplete;`, antes de `bookmarks`) y reexportado en `src/main.rs` (`autocomplete, config, memory, page_state, shields`); sin CEF/UI/estado ni dependencias nuevas; `Suggestion`/`MAX_SUGGESTIONS`/`suggestions`/helpers y sus 5 tests intactos; retirados `Bookmark`/`HistoryEntry` sin uso de `src/bookmarks.rs`/`src/history.rs`; **87 tests** (25 bin + 62 core); release sin warnings; docs actualizadas. |
| `feat/core-shields-page-gabriel-windows` | feature | PR #42 mergeado (`1437dc0`, `a22eb35`, 2026-12-21) | `jupiter-core`: `shields_page` (página interna de Escudos: sitio actual, stats, filtros, allowlist) movido a `crates/jupiter-core/src/shields_page.rs` (`pub mod shields_page;`, después de `shields`) con `parse_action`/`render_page`/`page_url`/`apply_action_to` puros y marca parametrizable; fachada CEF fina en `src/shields_page.rs` (`state`, `shields`, `config::save`, `native_ui::refresh_all`); 3 tests movidos + 1 puro de marca/`parse_action`; retirados `page_start_config`/`brand` sin uso de `src/page_theme.rs` y `html_data_url` sin uso de `src/state.rs`; **88 tests** (22 bin + 66 core); release sin warnings; docs actualizadas. |
| `feat/core-favicon-gabriel-windows` | feature | PR #44 mergeado (`9901b1c`, `549ddee`, 2026-12-21) | `jupiter-core`: `favicon` (`FaviconData`, `candidates`, `decode_icon`, `premultiply`, `fetch` con caché y descarga `ureq`; 4 tests) movido a `crates/jupiter-core/src/favicon.rs` (`pub mod favicon;`, entre `downloads` y `games`) y reexportado en `src/main.rs` (`autocomplete, config, favicon, memory, page_state, shields`); `browser.rs`/`native_ui.rs`/`state.rs` sin cambios; `image` pasa al core y el binario queda solo con `cef` + `jupiter-core` (se retiran `image`/`base64`/`ureq`); **88 tests** (18 bin + 70 core); release sin warnings; docs actualizadas; sin merge. |
| `feat/engine-load-hooks-gabriel-windows` | feature | PR #46 mergeado (`2cb67c2`, `8d76fd8`, 2026-12-21) | `EngineBackend`: `inject_shields(tab_id)` y `restore_snapshot(tab_id)` en el trait neutral; `CefBackend` sin tipos CEF y sin retener el Mutex de `state()` al tocar CEF; `TabLoadHandler` solo con `tab_id` (retirado `inject_shields_page` y `Arc<Shields>` del handler), `on_load_start`/`on_load_end` filtran frame principal y delegan en el backend (snapshot antes que Escudos); `FakeBackend` con `InjectShields`/`RestoreSnapshot`; **88 tests** (18 bin + 70 core); release sin warnings; docs actualizadas; sin merge. |
| `feat/engine-downloads-gabriel-windows` | feature | PR #48 mergeado (`6c9c3d0`, `4abd391`, 2026-12-21) | `EngineBackend`: `begin_download(tab_id, id, url, suggested) -> Option<String>`, `update_download(tab_id, id, url, suggested, received, total, percent, complete, canceled, interrupted)` y `allow_permission(tab_id, kind) -> bool`; `CefBackend` delega en `crate::downloads` y acepta solo `"multiple_downloads"`; `TabDownloadHandler`/`TabPermissionHandler` reciben `tab_id` y llaman al backend (cast `get_raw() as u32` intacto); `FakeBackend` con `BeginDownload`/`UpdateDownload`/`AllowPermission`; **88 tests** (18 bin + 70 core); release sin warnings; docs actualizadas; sin merge. |
| `feat/core-shortcuts-youtube-gabriel-windows` | feature | PR #50 mergeado (`15b951c`, `6d66cc7`, 2026-12-21) | `jupiter-core`: `youtube` (`YT_ADBLOCK_SCRIPT` byte a byte desde `src/youtube.rs`, `pub mod youtube;` tras `shields_page`, reexportado en `src/main.rs`; `app.rs` sigue usando `crate::youtube::YT_ADBLOCK_SCRIPT`) y parte pura de `shortcuts` (`Command`, `command_for`, constantes privadas y 10 tests puros en `crates/jupiter-core/src/shortcuts.rs`, `pub mod shortcuts;` entre `shields_page` y `youtube`); `src/shortcuts.rs` queda como fachada CEF con `pub use jupiter_core::shortcuts::{Command, command_for}`, `handle` (filtro KEYUP/CHAR y `FLAG_IS_REPEAT`), `run` y su test; **88 tests** (18 bin + 70 core; sin cambio de conteo); release sin warnings; `git diff --check` limpio; docs actualizadas; sin merge. |
| `experiments/egui-shell` | experimento | archivada/descartada | Spike egui + CEF OSR: peor RAM/CPU en 4K; referencia histórica. |

### Orden de trabajo vigente

1. **Hecho**: PRs #8-#18, #22, #24, #26, #28, #30, #32, #34, #36, #38, #40, #42 y #44 mergeados en `master` (orden #8 → #9 → #10 → #11 → #12 → #13 → #14 → #15 → #16 → #17 → #18; #22: tema/historial/marcadores/html en `jupiter-core`; #24: Escudos; #26: Juegos; #28: Paleta; #30: DevTools/inspección en `EngineBackend`; #32: Memoria; #34: Descargas; #36: Nueva pestaña; #38: Ajustes; #40: Autocompletado; #42: Página de Escudos; #44: Favicons), con docs consolidadas y **88 tests OK** (18 bin + 70 core). PR #46 mergeado (`2cb67c2`, `feat/engine-load-hooks-gabriel-windows`, `8d76fd8`): inyección de Escudos y restauración de snapshot en `EngineBackend`; **88 tests OK**. PR #48 mergeado (`6c9c3d0`, `4abd391`, `feat/engine-downloads-gabriel-windows`): descargas y permisos en `EngineBackend`; **88 tests OK**. PR #50 mergeado (`15b951c`, `6d66cc7`, `feat/core-shortcuts-youtube-gabriel-windows`, 2026-12-21): `youtube` y la parte pura de `shortcuts` en `jupiter-core`, fachada CEF con `handle`/`run`; **88 tests OK**. PR #52 mergeado (`9bfae4c`, `feat/chrome-ostentoso-gabriel-windows`): barra nativa más ostentosa; **90 tests OK** (10 bin + 80 core). PR #53 mergeado (`45b622c`, `feat/engine-lifecycle-gabriel-windows`): ciclo de vida de vista/pestaña en `EngineBackend`; **90 tests OK**. PR #54 mergeado (`03b434d`, `feat/engine-window-gabriel-windows`): ventana/sesión en `EngineBackend` (`create_main_window`/`set_window_title`/`quit`); **90 tests OK**. PR #55 mergeado (`b931ecc`, `feat/engine-frame-nav-gabriel-windows`): cargas internas de paleta/nueva pestaña/Ajustes/Escudos por `backend().navigate` (sin `frame.load_url` directo); **90 tests OK**. PR #56 mergeado (`b08c29c`, `perf/newtab-url-cache-gabriel-windows`): caché de `new_tab_url` + `data_url` con tabla hex (~15× más rápida); **91 tests OK** (11 bin + 80 core). PR #57 mergeado (`dd3731f`, `feat/clima-opcional-inicio-gabriel-windows`): clima opcional en el inicio con Open-Meteo (opt-in en Ajustes); **94 tests OK** (11 bin + 83 core). PR #58 mergeado (`3776a31`, `feat/build-windows-icono-segmentheap-gabriel-windows`): icono propio, metadatos, manifest `SegmentHeap` y modo GUI sin consola en Windows; **94 tests OK** (sin cambio de conteo). PR #59 mergeado (`2791349`, `feat/logo-visible-gabriel-windows`): logo 3D visible en barra de pestañas, titlebar y taskbar (bitmaps embebidos + `set_window_icon` + `WM_SETICON`); **94 tests OK**. PR #60 mergeado (`4de0b9c`, `feat/perfil-portable-gabriel-windows`): perfil CEF aislado en `<datos>/cef` y modo portable con `portable.txt`; **95 tests OK** (11 bin + 84 core). PR #61 mergeado (`b0565a9`, `feat/instancia-unica-urls-gabriel-windows`): instancia única con named pipe por perfil y apertura de URLs desde `argv`/2.ª instancia; **96 tests OK** (12 bin + 84 core). PR #62 mergeado (`0af8d90`, `fix/ventana-redimensionable-gabriel-windows`): `can_resize`/`can_maximize`/`can_minimize` → 1; ventana redimensionable y minimizable; **96 tests OK**. PR #63 mergeado (`7465a42`, `feat/theme-conf-gabriel-windows`): tema personalizado `theme.conf` en páginas internas y barra nativa; **98 tests OK** (12 bin + 86 core). PR #64 mergeado (`08809cb`, `fix/click-pestana-cierra-navegador-gabriel-windows`): acciones de botones diferidas al hilo UI (clic en pestaña/× ya no tumba el proceso) y título de ventana fijo `Jupiter Rust`; **98 tests OK**. PR #67 mergeado (`aeaa61f`, `feat/reabrir-pestana-cerrada-gabriel-windows`): Ctrl+Mayús+T reabre la última pestaña web cerrada (pila de 16 con `keep_awake`); **100 tests OK** (13 bin + 87 core). PR #68 mergeado (`feat/empaquetado-portable-instalador-gabriel-windows`): empaquetado portable `.zip` y script de instalador Inno Setup; **100 tests OK**. PR #69 mergeado (`feat/actualizaciones-github-gabriel-windows`): página de Actualizaciones (consulta GitHub Releases, semver, notas/tamaño/SHA-256 y enlace de descarga); **103 tests OK** (13 bin + 90 core).
2. **Siguiente inmediato**: completar la capa de motor agnóstica (`EngineBackend`): backends
   WebView2/Servo (ciclo de vida de vista/pestaña en PR #53, ventana/sesión en PR #54, cargas
   internas en PR #55, inyección de Escudos y snapshot en PR #46, DevTools/inspección en
   PR #30, descargas y permisos en PR #48 mergeado, `6c9c3d0`, `4abd391`); más rendimiento
   real (arranque/RAM/CPU; optimizaciones en PR #56 y #58) y producto restante
   (aplicador nativo de actualizaciones + compilar instalador con ISCC, Doom, H.264-AAC;
   clima en PR #57, perfil/portable en PR #60, instancia única/URLs en PR #61, portable en
   PR #68 y página de Actualizaciones en PR #69, importar marcadores HTML en PR #71 y bóveda local de
   contraseñas cifrada + importar CSV en PR #72, perfiles múltiples con UI en PR #73 y
   autollenado/guardado de contraseñas en webs en PR #74 y aplicador nativo de actualizaciones +
   release en PR #75, presets JSON en PR #76 e instalador Inno Setup compilado/probado + release
   v0.1.0 publicada en PR #77, importar historial en PR #78, Doom offline en PR #79 y
   privacidad/borrar datos + abrir descargas/PDF externo en PR #80 y reordenar pestañas en
   PR #81, modo incógnito real en PR #82, socket Unix de instancia única en PR #83, aviso de
   incógnito en la nueva pestaña en PR #84, exportar/importar ajustes en PR #85, Solo HTTPS
   opt-in en PR #86, accesibilidad básica en PR #87 y CI Windows+Linux en PR #88 (valida el
   `cfg(unix)` del socket en Linux); faltan firma de código, publicación automática de
   releases, prueba GUI del socket en Linux y arrastrar pestañas; ideas de ytm-rs en
   `docs/REFERENCIA-YTM-RS.md`); y **Servo S2b**
   reutilizando el núcleo ya extraído (`page_theme`, `history`, `bookmarks`, `autocomplete` en
   PR #40 mergeado, `html`, `shields`, `shields_page` en PR #42 mergeado, `games`, `palette`,
   `memory`, `downloads`, `newtab` en PR #36 mergeado, `settings` en PR #38 mergeado,
   `favicon` en PR #44 mergeado, `youtube` y la lógica pura de `shortcuts` en PR #50 mergeado
   `6d66cc7`, y `page_state`).
3. **Main CEF**: benchmark reproducible y ajustes de procesos/GPU medidos; producto restante
   (perfil persistente, updater/instaladores, Doom offline y decisión H.264/AAC; clima opcional
   ya en PR #57).
   **WebView2 en Windows** (`experiments/webview2-windows`, `c8e0f45`) ya está medido como PoC:
   gana distribución/arranque/códecs (H.264/AAC + AV1/VP9 HW), pero no cumple RAM/procesos
   ni CPU 4K → no se promociona; sigue como laboratorio / posible modo ligero Windows.
4. **En paralelo**: **`experiments/servo-shell`** S0–S5 validados (`1558324`, sin merge;
   WebGL/WebGL2 reales, WebGPU adapter/device, audio aislado, historial propio 14/14; YouTube
   bloqueado por falta de `MediaSource`/MSE; **S5: se queda en laboratorio, no promocionar**;
   congelado y revisar releases mensuales de Servo). Detalle en
   [`docs/PLAN-EJECUCION.md`](PLAN-EJECUCION.md).

## 3. Línea main (CEF): reducir recursos ya

### 3.1 Memory Saver v3 (✅ integrado en `master`, PR #12; validado en Linux y Windows/Victus el 2026-12-21)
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
- **Medido (Linux/Xvfb)**: 3 pestañas despiertas 9 procs / 503,7 MiB PSS / 338,9 privada → 2
  dormidas 7 procs / 462,6 MiB / 316,3 privada (−41,1 MiB) y 0,60 % CPU; `paging.bin` 277 B con
  formulario/scroll restaurados sin contraseña/hidden. Detalle en `docs/BENCHMARK.md`.
- **Windows/Victus (2026-12-21)**: validado en vivo (indicador `◌ 2 · ~33 MB` por fallback de RAM disponible, `paging.bin` 262 B, snapshot/restauración y `sleep_never=localhost`); detalle en `docs/BENCHMARK.md`. `memory.rs` pasa a `jupiter-core` en PR #32 (`0e3d54f`).

### 3.2 WebView2 en Windows (PoC medida 2026-12-21, no promocionada)
- **Por qué**: en Windows comparte el runtime de Edge (sin copiar los ~435 MB de CEF), `.exe`
  diminuto, compatibilidad Blink/V8 alta. En Linux no aplica (WebKitGTK/WKWebView son otros
  motores).
- **Cómo**: detrás de una capa de motor agnóstica (mismo núcleo Rust de config/sesión/
  historial/marcadores/Escudos/Memory Saver), backend WebView2 para Windows.
- **Puerta**: debe medir RAM/arranque/tamaño y pasar webs críticas; si no supera a CEF o
  complica el mantenimiento, se queda como laboratorio Windows.
- **No** es Rust puro: sigue siendo Chromium/Blink/V8; ahorra runtime/empaquetado y puede
  compartir procesos del sistema.
- **Resultado de la PoC (`experiments/webview2-windows`, `c8e0f45`)**: 409 KB de exe + Edge
  WebView2 159 del sistema; nueva pestaña 7 procs/327 MiB WS/159 priv vs CEF 5/307/198;
  YouTube 4K60 AV1 8 procs/1103/844/0,42 núcleo (1 frame perdido/15 s) vs CEF 7/1289/1147/
  0,24–0,25; arranque 608 ms vs 1663 ms; H.264/AAC + AV1/VP9 4K con `powerEfficient=true`;
  bloqueo local/cosméticos/atajos/formulario OK. **Falla la puerta** (más procesos y WS en
  reposo, +75 % CPU en 4K): se queda como laboratorio o posible modo ligero Windows, no como
  backend principal.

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
  Rust), Nova (motor JS experimental en Rust), Lumen (motor/runtime JS en Rust, MIT, JIT
  x86-64/ARM64, declara 100 % Test262; sin HTML/CSS/DOM: no es un navegador), Ladybird
  (navegador independiente activo, C++/Rust, no embebible como CEF).

### 4.2 Arquitectura objetivo
- **Núcleo agnóstico de motor** (prioridad antes de escribir mucho Servo):
  - `config`, sesión, `history`, `bookmarks`, `autocomplete`, `shields` (`adblock-rust`), `memory`,
    `downloads`, `newtab`, `settings`, `shields_page`, `page_state`, `page_theme`/páginas internas, paleta y juegos ya son Rust
    (tema, historial, marcadores, autocompletado, Escudos y página de Escudos, juegos, paleta, Memoria, Descargas, Nueva pestaña y
    Ajustes compartidos en `jupiter-core`; `memory` en PR #32 mergeado `0e3d54f`; `downloads` en PR #34 mergeado
    `a71a01e`; `newtab` en PR #36 mergeado `c1f5ad0`, `4b2b040`; `settings` en PR #38 mergeado `126b993`, `d67c2e5`;
    `autocomplete` en PR #40 mergeado `2e191ea`, `13e4907`; `shields_page` en PR #42 mergeado `1437dc0`, `a22eb35`;
    `favicon` en PR #44 mergeado; `youtube` y la lógica pura de `shortcuts` en PR #50 mergeado `6d66cc7`).
  - Definir una interfaz `EngineBackend` (crear pestaña, navegar, atrás/adelante, recargar,
    título/URL/load/favicon, ejecutar JS y canal de consola, find/zoom, contexto/DevTools,
    descargas) con implementación **CEF** actual y luego **Servo**. **Hecho (PR #15 y
    #16) y el crate compartido `jupiter-core` con `config`/`page_state` (PR #17) y
    `page_theme`/`history`/`bookmarks`/`html` (PR #22):**
    `engine.rs` con operaciones de pestaña, `CefBackend` y eventos neutrales
    (`EngineEvent`/`EngineEventSink`); quedan ciclo de vida y ampliar la interfaz. El
    laboratorio Servo podrá depender de `crates/jupiter-core`.
  - No reescribir UI nativa todavía: primero aislar lógica; la UI del lab puede ser
    winit + egui/Slint/GTK o el shell mínimo de Servo.
- **Medir siempre con el mismo protocolo** (ver §6).

### 4.3 Hitos y puertas
- **S0 — Entorno y shell mínimo** (Linux primero): ✅ **completado con salvedades**
  (`experiments/servo-shell` commit `34d5fd0`, mediciones actuales en sync `d3ff659`):
  `servo = "=0.9.0"` + `mozjs_sys` precompilado, shell winit 0.30 con
  local/HTTP/entrada/scroll/multiproceso y scripts reproducibles en `s0/`. Medido en Xvfb:
  1 proceso / ~236 MiB PSS / ~216 privada / 3,2–4,7 % CPU, arranque ~0,19 s, binario
  ~152,5 MiB. **Build limpio validado** (`ff4152f`, `7b82022`): clang 18 normal en 25:13
  (binario 152,37 MiB, smoke OK); `MOZJS_FROM_SOURCE=1` con clang-19 en 46:42 (binario
  151,41 MiB, SpiderMonkey real, smoke 3/3 OK); workarounds de fontconfig/libz-sys retirados
  (solo `PKG_CONFIG=/usr/bin/pkg-config`).
- **S1 — Navegación** (Linux): ✅ **completado con salvedades** (`experiments/servo-shell`
  `s1/`, S1 `c7d0f06`, sync master `d3ff659`): 1–3 `WebView` por pestaña compartiendo
  rendering context (`show`/`hide`/`set_focused`), `load`/`reload`/`go_back`/`go_forward`,
  barra de dirección Ctrl+L (overlay `data:`), atajos Ctrl+T/W/Tab/R/Q/Alt+←/→, páginas
  `file://`/HTTP/`data:`, `--multiprocess`; smoke Xvfb 6/6 escenarios, 31/31 checks, 0
  huérfanos. Medido: 1 p 236,78 MiB PSS / 47 hilos; 3 p 243,63 MiB (+6,85) / 49 hilos en
  1 proceso; mp 3 p 4 procs / 261,02 MiB; binario ~152,52 MiB. Sin chrome persistente,
  `ProtocolHandler` `jupiter:` ni animación/timers todavía.
- **S2a — `jupiter-core` + `jupiter://` + sesión**: ✅ **hecho** (`0aab5f1`, `s2/`):
  `servo-s2-shell` depende de `jupiter-core`; `ProtocolRegistry`/`ProtocolHandler` sirven
  `jupiter://newtab` y `jupiter://settings` (acento/fondo/buscador con `config::save`),
  `session.txt` + `--restore-session`; build normal 24:39 (152,51 MiB), smoke 27/27 checks
  mono/mp, newtab 241,02 MiB PSS/47 hilos. S2 sigue abierto para S2b.
- **S2c — Memory Saver y Escudos reales**: ✅ **hecho** (`965e3e2`, sin merge):
  `page_state` con `--sleep-after-secs`/`--no-sleep`, config/LRU, captura/cierre/recreación de
  WebView y restauración de formulario/scroll (`history_restore=metadata_only`); Escudos con
  bloqueo real de red (`load_web_resource` + `intercept().cancel()`) + stats/allowlist +
  cosméticos/scriptlets/cookies/YouTube; paleta `activate`/`newtab`; **sin API de descargas**.
  Build 154,66 MiB sin warnings, smoke Xvfb **128/128 checks** mono/mp, 0 huérfanos; 3
  pestañas mono 251,42→249,84 MiB PSS (−1,58), mp 270,32→248,20 MiB (−22,1; −2 procs;
  −30 hilos). Siguiente **S2d/S3**: chrome/popups persistentes, animación/timers, historial
  nativo, matriz de webs reales/YouTube y S4 medios/GPU. En el binario quedan utilidades CEF (`browser.rs`,
  `client.rs`, `native_ui.rs`, `engine.rs`, `state.rs`, etc.) y ya no quedan módulos puros
  extraíbles evidentes; pendientes reales: reutilizar todo el núcleo en Servo S2b,
  `EngineBackend` (backends WebView2/Servo; ciclo de vida de vista/pestaña en PR #53,
  ventana/sesión en PR #54, cargas internas en PR #55, inyección/snapshot en PR #46,
  descargas/permisos en PR #48 y DevTools/inspección en PR #30 ya hechos), rendimiento real y producto.
- **S3 — Matriz de compatibilidad**: ✅ **hecho** (`7f4e9a9`, `s3/`): 15 escenarios en Xvfb
  aislado, 15/15 salidas 0, 0 crashes/huérfanos. OK: control `jupiter://newtab`, local-heavy
  (y mp), login local real (POST/303/HttpOnly cookie/welcome), Wikipedia ES, Hacker News,
  MercadoLibre (con salvedades), OpenStreetMap (Leaflet real). Parciales: GitHub (timeout 30 s,
  `IntersectionObserver`), Google Docs (login), YouTube (página ok, `<video>` readyState 0
  sin `src`: binario sin `media-gstreamer`), AliExpress (`fetchStart` ausente), Reddit
  (feed real), Excalidraw (`indexedDB`). Fallo: Mastodon (`indexedDB`/`IntersectionObserver`).
- **S4 — Medios/GPU**: ✅ **S4a `45451ab` + S4b/S2d `e5457ce`** (`s4/`, `s4b/`):
  `media-gstreamer` + GStreamer 1.24.2; playback local VP9/VP8/H.264+AAC y H.264 progresivo
  remoto OK; audio aislado PipeWire sink nulo (`sink-input RUNNING`, 12/12) sin audible real;
  WebGL1/2 reales con llvmpipe y WebGPU adapter/device Intel HD 520 (+31 crates, binario
  174,30 MiB); **YouTube sigue sin reproducir** (`MediaSource` ausente en Servo 0.9.0, fallo
  estructural); VA-API eliminado por `servo-media-gstreamer`; historial propio por pestaña
  14/14 tras dormir/restore; 9/9 salidas 0; **no promocionar**. Detalle en `s4b/REPORT.md`.
- **S5 — Evaluación/puerta**: ✅ **hecho** (`1558324`, `s5/REPORT.md`): **se queda en
  laboratorio, no se promociona** a `master`/modo ligero público (MSE/YouTube, APIs web,
  VA-API, audio audible real, chrome/popups, descargas sin API y DRM pendientes; no cumple
  ≥30 % recursos con paridad + CPU/1080p no peor + matriz). Congelar S4b como referencia y
  revisar releases mensuales de Servo; en `master` seguir con CEF + `jupiter-core`
  (instalador Windows/ISCC + firma/release, H.264/AAC, i18n/CI; presets JSON PR #76 hechos).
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
- **WebView2 Windows**: PoC de recursos ya medida (`experiments/webview2-windows`, `c8e0f45`):
  no promocionada; solo como laboratorio/modo ligero opcional.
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
