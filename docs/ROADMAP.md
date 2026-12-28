# ROADMAP — backlog vivo de Jupiter Rust

> **Único backlog de trabajo.** Actualizado: 2026-12-25. Reglas y puerta de motor:
> [`AGENTS.md`](../AGENTS.md). Foto actual: [`ESTADO.md`](ESTADO.md).
> Un item se mueve a ✅ solo con su criterio de aceptación cumplido y verificado en el PR.
> Historial de bloques anteriores: [`docs/historial/`](historial/).

## Ahora (este ciclo)

### 1. Limpieza de proceso y documentación ✅ (PR de docs, 2026-12-25)
- `AGENTS.md` + `CLAUDE.md` como contrato corto; `docs/ESTADO.md` como foto actual (sin
  bitácora); este `ROADMAP.md` como único backlog; `README.md`, `MAPA.md` y `BENCHMARK.md`
  resumidos; histórico completo movido a `docs/historial/`; fallos CEF extraídos a
  `docs/CEF-FALLOS.md`.
- `scripts/verify.sh` (tests + clippy + diff + enlaces + conteo de tests) y
  `scripts/check_docs_links.py`; worktrees prunables eliminados y ramas locales mergeadas
  borradas.
- **Criterio de aceptación**: `bash scripts/verify.sh` verde; sin enlaces internos roto en docs
  vivos; ningún doc vivo con bitácoras de PRs.

### 2. Decisión de códecs/DRM (#106)
- **Objetivo**: decidir con datos cómo cubrir H.264/AAC y DRM sin perder el foco en rendimiento.
- **Progreso (2026-12-25)**: sonda interactiva en `docs/pruebas/codecs.html`, guía/matriz en
  `docs/CODECS-DECISION.md` y baseline CEF 158 Linux medido
  (`docs/pruebas/resultado-cef-158-linux-2026-12-25.json`: H.264/AAC/HEVC no; VP9/AV1/Opus/
  Vorbis/MP3 sí; EME expone API pero Widevine/PlayReady/ClearKey dan `NotSupportedError`).
  **Sonda Windows hecha (2026-12-28)**: CEF 158 sin H.264/AAC/HEVC ni EME; WebView2 159 con
  H.264/AAC/VP9/AV1 hardware y EME Widevine/PlayReady/ClearKey disponible (HEVC no); JSON en
  `docs/pruebas/resultado-*-windows-2026-12-28.json` y tabla en `CODECS-DECISION.md`.
  **Falta**: matriz de webs/servicios reales con cuentas de prueba (YouTube, H.264 webs,
  videollamada, Netflix/Disney+/Spotify Web) y decidir.
- **Matriz mínima** (anotar resultado y SO en `docs/CODECS-DECISION.md`/issue #106): YouTube
  4K/1080p, X/Instagram/TikTok (MP4 H.264/AAC), una videollamada, y un servicio con DRM
  (Netflix/Disney+/Spotify Web). Probar en Windows/Victus (WebView2 con runtime compartido de
  Edge) y en Linux (CEF y WebKitGTK).
- **Opciones a decidir** (una o varias): (a) mantener fallback (ya hay aviso automático de
  vídeo no soportado) y documentar la limitación; (b) canal Windows "full" con WebView2
  (H.264/AAC/DRM, exe 409 KB, pero más RAM/CPU en reposo y solo Windows); (c) build de CEF con
  códecs solo si la licencia/patentes y la procedencia son aceptables (no embeber builds de
  terceros sin auditar); (d) reproductor nativo fallback fuera de `<video>`.
- **Criterio de aceptación**: decisión escrita en `docs/CODECS.md` + item(s) concretos movidos a
  Siguiente/Después; sin cambios en `master` antes de decidir.

### 3. Continuar laboratorio de motores solo con hipótesis clara
- **WebView2 (Windows)**: completar suspensión/descarte real de pestañas en
  `experiments/webview2-windows-avances` y medir 1/3/5 pestañas vs CEF; DRM real con runtime
  compartido. Solo seguir si el canal "full" (item 2) se elige.
- **WebKitGTK (Linux)**: pendiente 4K60 real, sonido audible, atajos interactivos y medir en GPU
  con VA-API VP9/AV1 (en Skylake HD 520 no hay perfiles VA-API VP9/AV1). Solo seguir si se
  apuesta por un modo ligero Linux; recordar que hay que rehacer la UI (CEF Views no existe).
- **Servo**: revisar releases mensuales; reabrir solo si aparecen MSE/`MediaSource`,
  `mediaCapabilities`, APIs faltantes o VA-API. Política upstream «No AI»: usar como dependencia,
  no enviar parches generados por IA.
- **Criterio de aceptación**: cada avance se documenta en `docs/EXPERIMENTOS.md` con medición y
  veredicto; sin merge a `master` sin pasar la puerta.

## Siguiente (tras Ahora)

### 4. Arrastrar y reordenar pestañas con el ratón (#108)
- Arrastrar una pestaña en la barra nativa para reordenar (mover visual + soltar), guardar
  `session.txt` al instante; no romper clic/cierre (fallo CEF #22) ni el reordenado por teclado
  y paleta (PR #81).
- **Criterio de aceptación**: reordenar con ratón real en Xvfb/Windows, orden persistido tras
  reiniciar, sin procesos/renderers extra, tests puros del cálculo de posición si aplica y smoke
  UIA/captura.

### 5. Fallback automático de vídeo no soportado ✅ (2026-12-25)
- `MEDIA_WATCH_SCRIPT` (`src/app.rs`) detecta errores de códec 3/4 en `<video>`/`<audio>` del
  marco principal y avisa una vez por página por consola (`__JUPITER_MEDIA_UNSUPPORTED__`);
  `ConsoleSignal::MediaUnsupported` → `EngineEvent::MediaUnsupported` →
  `browser::show_media_unsupported_notice` inyecta un aviso discreto con textos es/en/ru
  (`crates/jupiter-core/src/media_notice.rs`) y botones «Abrir en el navegador del sistema»
  (`https://jupiter.invalid/open-system`, interceptado en `client.rs`) y «Cerrar aviso».
- **Verificado**: 187 tests OK (17 bin + 170 core), clippy sin avisos; smoke real en Xvfb con
  fixture HTTP: `<video>` con MP4 H.264 falso disparó error 4, apareció el aviso, el botón llamó
  a `xdg-open` con la URL sin navegar, cerrar lo quita y un segundo error no lo duplica; 0
  procesos extra. Limitación: sitios cuyo fallo de DRM no dispara error de medio no lo muestran.

### 6. Accesibilidad con lector de pantalla (#109)
- Verificar flujos con NVDA/Narrator en Windows (o equivalente) y documentar límites de CEF
  `LabelButton` (rol/estado checked va en el nombre accesible). Añadir lo que falte en barra,
  popup de Escudos, barra de búsqueda y sugerencias.
- **Criterio de aceptación**: checklist firmada en el issue y `docs/ESTADO.md` actualizado.

### 7. Validación de la GUI en Linux real (#107)
- X11 y Wayland, HiDPI/escalado, VA-API con GPU compatible, instancia única (socket Unix),
  diálogos nativos y `.deb` instalado. Anotar resultados y cifras en `docs/ESTADO.md` y
  `docs/BENCHMARK.md` (SO/máquina/contexto).
- **Criterio de aceptación**: informe en el issue y límites actualizados en `ESTADO.md`.

### 8. Empaquetado Linux adicional (#126)
- Evaluar AppImage y/o RPM (ya hay `.deb` + `.tar.gz` + `.desktop`). Si no aporta valor claro,
  cerrar el issue con la decisión documentada.
- **Hecho (rama)**: `.rpm` opcional en `scripts/package-linux.sh` con `rpmbuild` (spec generado,
  mismo árbol que el `.deb`, `--no-rpm` para omitirlo, checksum en `SHA256SUMS-linux.txt`) y en
  el workflow de release (instala `rpm` y publica el asset).
- **Decisión AppImage: descartado**. Con CEF/Chromium el sandbox (`chrome-sandbox` con SUID o
  user namespaces) choca con el montaje FUSE de solo lectura de AppImage (el helper pierde SUID;
  exigiría `--no-sandbox`, rebajando seguridad), además de depender de FUSE/`libfuse2` (ausente
  por defecto en Ubuntu 24.04+ y Fedora) y del tamaño (~388 MB comprimido). El `.tar.gz` portable
  ya cubre ejecutar sin instalar y `.deb`/`.rpm` la integración de escritorio.
- **Pendiente (no se puede probar desde Windows)**: instalar, lanzar desde menú y desinstalar el
  `.rpm` en Fedora y openSUSE limpios. Si falla, corregir el spec o retirar el `.rpm` del release.
- **Criterio de aceptación**: `.rpm` probado en entorno limpio (Fedora/openSUSE) o issue cerrado
  con motivo documentado.

## Después / aparcado

- **Firma de código (#105)**: requiere certificado Authenticode; documentar proceso, firmar
  instalador y exe y verificar que SmartScreen no avisa. Sin certificado no hay trabajo de código.
- **Más idiomas**: añadir `locales/<código>.txt` + entrada en `LANGUAGES`; el test de paridad
  exige las mismas claves/placeholders.
- **Sincronización entre dispositivos** (opcional, fuera de alcance actual).
- **Rendimiento CEF**: cualquier flag/feature nueva se mide contra la referencia de
  `docs/BENCHMARK.md` antes de tocar `src/app.rs`; no promocionar flags con ganancias marginales
  que reduzcan aislamiento.
- **Canal Windows WebView2** o **modo ligero Linux WebKitGTK/wry**: solo si el item 2/3 los elige
  y con la puerta de `AGENTS.md`.

## Referencia histórica

Los planes y bitácoras anteriores están congelados en `docs/historial/`:
[PLAN-EJECUCION-2026-12](historial/PLAN-EJECUCION-2026-12.md),
[PLAN-RAMAS-2026-12](historial/PLAN-RAMAS-2026-12.md),
[ESTADO-2026-12](historial/ESTADO-2026-12.md),
[MAPA-2026-12](historial/MAPA-2026-12.md),
[BENCHMARK-2026-12](historial/BENCHMARK-2026-12.md),
[README-2026-12](historial/README-2026-12.md).
