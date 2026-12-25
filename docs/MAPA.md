# Mapa del proyecto — Jupiter Rust

> Foto funcional al **2026-12-25**. Reglas: [`AGENTS.md`](../AGENTS.md) · Estado:
> [`ESTADO.md`](ESTADO.md) · Backlog: [`ROADMAP.md`](ROADMAP.md).
> El detalle histórico (bloques 8a-1…8a-66, con PRs y mediciones) está congelado en
> [`historial/MAPA-2026-12.md`](historial/MAPA-2026-12.md).

## 1. Qué es

Navegador de escritorio **Windows y Linux** con **interfaz nativa en Rust** (widgets CEF Views)
sobre **CEF/Chromium 158**. El shell, la UI, la lógica de pestañas/sesión, Escudos, Memory Saver,
descargas, perfiles, contraseñas, i18n y las páginas internas están en Rust (`src/` +
`crates/jupiter-core`); el renderizado web y la plataforma web los aporta CEF (C++). Sin
React/Electron/Node en la barra, sin servidor HTTP local y sin IPC para la UI.

Identidad: tema **Tierra** con acento **Óxido** por defecto; páginas internas planas y cálidas.
Idiomas: español, inglés y ruso (auto-detección del locale del sistema; `language=auto`).

## 2. Mapa de módulos

| Capa | Dónde | Responsabilidad |
|---|---|---|
| Arranque / CefApp | `src/main.rs`, `src/app.rs` | `CefInitialize`, `--apply-update`, flags de rendimiento/GPU, scripts inyectados (UA Google Chrome, YouTube, media-watch) |
| Capa de motor | `src/engine.rs` | `EngineBackend` neutral (ids `u32`, sin tipos CEF) + `CefBackend` + `EngineEvent`/`EngineEventSink`; también ciclo de vida de vista/ventana, DevTools, descargas, inyección/snapshot |
| Navegador / estado | `src/browser.rs`, `src/state.rs`, `src/client.rs`, `src/shortcuts.rs`, `src/single_instance.rs` | Ventana, pestañas, historial propio, sesión, Memory Saver, handlers/delegados CEF, atajos, instancia única (pipe/socket Unix) |
| UI nativa | `src/native_ui.rs`, `src/win_chrome.rs`, `src/icons.rs` | Barra, pestañas, campo de direcciones, autocompletado, búsqueda, marcadores, menú ☰, popup Escudos, DWM Windows |
| Fachadas CEF por página | `src/{settings,history,bookmarks,downloads,newtab,palette,shields_page,games,passwords,profiles,privacy,update,page_theme,favicon}.rs` | Leen `Config`/estado y sirven el render puro de `jupiter-core` |
| Núcleo puro (`jupiter-core`) | `crates/jupiter-core/src/` | `config`, `page_state`, `memory`, `page_theme`, `history`, `history_import`, `bookmarks`, `autocomplete`, `html`, `shields`, `shields_page`, `games`, `palette`, `downloads`, `newtab`, `settings`, `favicon`, `privacy`, `profiles`, `passwords`, `update`, `i18n`, `shortcuts`, `youtube` — sin CEF/UI |
| i18n | `crates/jupiter-core/locales/{es,en,ru}.txt` | Catálogos `clave=texto` con test de paridad de claves/placeholders |
| Datos de usuario | `<data_dir>` (`%LOCALAPPDATA%\JupiterRust` / `~/.local/share/JupiterRust`, o `./data` con `portable.txt`) | `config.txt`, `session.txt`, `history.txt`, `bookmarks.txt`, `lists-v2.txt`, `paging.bin`, `vault.bin`, `profiles/`, `theme.conf` |

## 3. Cobertura funcional (estimación para «usuario promedio»)

| Bloque | Estado | Qué hay | Qué falta |
|---|---|---|---|
| 1. Navegación diaria y pestañas | ✅ | Pestañas múltiples, autocompletado, historial, marcadores + barra, sesión persistente, fijar/dormir, reabrir cerrada, reordenar por teclado/paleta, pantalla completa, instancia única, descargas | Arrastrar pestañas con ratón (#108); ventana privada separada (opcional) |
| 2. Compatibilidad web y multimedia | 🟡 | Chromium 158 (HTML/CSS/JS/WebGL); AV1/VP9/VP8/Opus/MP3 con HW cuando la GPU lo permite; YouTube sin anuncios; UA/Client Hints como Google Chrome; aviso automático si un vídeo/audio falla por códec no soportado y fallback al navegador del sistema | **H.264/AAC/HEVC y DRM (Widevine/PlayReady)** fuera del CEF oficial: decisión #106 (`CODECS.md`) |
| 3. Privacidad y Escudos | ✅ | Escudos (EasyList/EasyPrivacy/uBO/YouTube, cosméticos, scriptlets, cookies), allowlist, Solo HTTPS opt-in, Privacidad/borrar datos, incógnito real + aviso | Bloqueo de huella/proxy (no planificado) |
| 4. Ajustes y apariencia | ✅ | Memory Saver/`sleep_never`, buscador, temas (10 presets + `theme.conf` + acento/fondo), exportar/importar ajustes, clima opt-in, i18n es/en/ru, Mica experimental apagado | Más idiomas si se piden; Mica real no es posible con vistas opacas |
| 5. Descargas | ✅ | Guardado automático en `~/Downloads`, nombre saneado/único, progreso, página, pausar/reanudar/cancelar, abrir/PDF/carpeta, vaciar lista | — |
| 6. Datos personales y migración | ✅ | Importar marcadores HTML e historial (Chrome/Edge/Brave/Firefox), bóveda AES-256-GCM + importar CSV, autollenado/guardado, perfiles múltiples, portable | Sincronización entre dispositivos (opcional, fuera de alcance) |
| 7. Distribución y actualización | 🟡 | Releases Win (setup+portable) y Linux (tar.gz+.deb+.desktop), CI Win+Linux, release automática, actualizador nativo con SHA-256, perfiles/portable | Firma de código (#105); rpm/AppImage opcional (#126) |
| 8. Extensiones y ecosistema | 🔒 | Funciones nativas equivalentes (Escudos, ajustes, juegos, clima, tema) | Extensiones Chrome: API eliminada en M128, imposibles en CEF 158 |
| 9. UX, atajos y accesibilidad | 🟡 | Atajos completos, paleta `Ctrl+K`, barra nativa pulida, menú ☰, nombres accesibles UIA y foco corregido, `focus-visible`/`prefers-reduced-motion`, i18n | Arrastrar pestañas (#108), validación con lector de pantalla real (#109) |

**Lectura**: es un navegador diario sólido para usuario técnico. El techo para «usuario
promedio» está en el bloque 2 (H.264/AAC/DRM) y en la firma de código (#105). La metodología
histórica de la estimación porcentual está en
[`historial/MAPA-2026-12.md`](historial/MAPA-2026-12.md) §2.3.

## 4. Lo que NO está en Rust y palancas reales

| Pieza no-Rust | Qué controlamos desde Rust | Optimizaciones aplicadas / palancas |
|---|---|---|
| **Chromium/CEF** (Blink, V8, GPU, red) | `CefSettings`, switches (`app.rs`), ciclo de vida de vistas/pestañas, red (`ResourceRequestHandler`), inyección JS, perfil/caché | Memory Saver v3 (paginación gzip, snapshot, LRU, audio-aware, `sleep_never`), arranque dormido, perfil aislado/portable, SegmentHeap (Windows), `data:` cacheado, flags medidos (no se promocionan los que solo dan ~−3 % PSS) |
| **CEF Views** (widgets C++ de la ventana) | Layout, colores planos, hover, iconos bitmap propios, DWM | Barra nativa propia, iconos vectoriales en Rust, acciones diferidas (`post_task`) para evitar crash #22, `on_theme_changed` reaplica fondos (#12) |
| **Códecs H.264/AAC/HEVC y DRM** | Nada dentro de `<video>`; solo fallback/avisos/elección de motor | CEF oficial sin códecs propietarios; alternativas en [`CODECS.md`](CODECS.md) y [`EXPERIMENTOS.md`](EXPERIMENTOS.md) |
| **Extensiones Chrome** | Funciones nativas equivalentes | Imposibles en CEF 158 (API eliminada en M128) |
| **Drivers/VA-API/DirectComposition** | Flags por SO y benchmark | Windows: `--disable-direct-composition` evita bucle GPU AMD; Linux: `AcceleratedVideoDecodeLinuxGL`, `VaapiIgnoreDriverChecks`, `ignore-gpu-blocklist`; medir cualquier cambio |
| **Contenido web y JS de terceros** | Bloqueo de red, cosméticos/scriptlets, scripts tempranos | Escudos + YouTube; el peso de YouTube (JS/DOM + búfer MSE) domina el CPU en 1080p |

## 5. Motores alternativos (resumen)

CEF es el motor estable de `master`. Experimentos medidos en ramas `experiments/*` (detalle en
[`EXPERIMENTOS.md`](EXPERIMENTOS.md), cifras en [`BENCHMARK.md`](BENCHMARK.md)):

| Motor | Resumen | Veredicto |
|---|---|---|
| WebView2 (Windows) | H.264/AAC/HEVC/AV1/VP9 HW + DRM vía Edge; exe 409 KB; reposo 7 procs/327 MiB WS vs CEF 5/307; 4K60 +~75 % CPU | Laboratorio; candidato a canal "full" Windows (#106) |
| WebKitGTK (Linux) | Reposo 3 procs/186 MiB PSS vs CEF 8/423; YouTube 1080p60 real con H.264+VA-API 953 MiB PSS (CEF 1146 VP9); sin EME; UI nueva | Laboratorio; candidato a modo ligero Linux |
| wry/Tauri | Shell 923 KB sobre WebKitGTK/WebView2; `discard` ~227 MiB PSS planos; sin intercepción de red ni DRM | No es un motor; opción de shell ligero |
| Servo 0.9 | S0–S5; sin MSE/YouTube, APIs faltantes, sin VA-API/DRM | Congelado en laboratorio; revisar releases |
| Gecko/Firefox | Sin API de embedding de escritorio | Descartado |
| egui + CEF OSR | 334 MiB vs 293 en reposo; 0,84 vs 0,24 núcleo en 4K | Descartado |

## 6. Documentos

- Vivos: [`AGENTS.md`](../AGENTS.md), [`ESTADO.md`](ESTADO.md), [`ROADMAP.md`](ROADMAP.md),
  [`BENCHMARK.md`](BENCHMARK.md), [`EXPERIMENTOS.md`](EXPERIMENTOS.md), [`CODECS.md`](CODECS.md),
  [`CEF-FALLOS.md`](CEF-FALLOS.md), [`TESTING.md`](TESTING.md), [`CONTRIBUTING.md`](../CONTRIBUTING.md),
  [`I18N.md`](I18N.md), [`UI-EGUI.md`](UI-EGUI.md), [`LANZAMIENTO.md`](LANZAMIENTO.md),
  [`REFERENCIA-YTM-RS.md`](REFERENCIA-YTM-RS.md), [`CHANGELOG.md`](../CHANGELOG.md).
- Histórico: [`historial/`](historial/).
