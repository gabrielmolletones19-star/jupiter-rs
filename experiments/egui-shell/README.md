# Spike `egui-shell`: eframe/egui 0.38 + CEF OSR

Prototipo aislado para medir el rediseño visual estilo OpenCode / ytm-rs **sin tocar `master`**.
Vive en la rama `experiments/egui-shell` y sigue el plan de [`docs/UI-EGUI.md`](../../docs/UI-EGUI.md).

## Qué prueba

- **Interfaz**: `eframe/egui 0.38.1` (backend `glow`) + `modern-egui 0.3.0` (tema oscuro con
  acento violeta) + `egui-phosphor 0.15` (iconos). Pestaña tipo pill, barra redondeada con
  candado, chips de marcadores, estado y píldora `egui 0.38 · CEF OSR`.
- **CEF en modo windowless (OSR)**: `windowless_rendering_enabled=1`, `windowless_frame_rate=60`,
  `multi_threaded_message_loop=1`. `RenderHandler::on_paint` recibe BGRA y lo convierte en una
  textura RGBA de egui; al llegar un frame se llama `egui::Context::request_repaint()` (la UI de
  egui duerme cuando no hay frames).
- **Entrada reenviada a `BrowserHost`**: ratón (mover/clic), rueda, foco, resize y teclado
  (`RAWKEYDOWN` + `CHAR` + `KEYUP`, como recomienda CEF para OSR).
- **Mismo tuning de Chromium** que Jupiter (`disable-direct-composition` en Windows, features
  de fondo desactivadas) y el script de bloqueo de anuncios de YouTube copiado de `src/youtube.rs`.

Limitaciones deliberadas del spike: una sola pestaña, sin Memory Saver, Escudos, historial,
descargas ni pestañas reales. Es una sonda de rendimiento y aspecto, no un navegador completo.

## Compilar y ejecutar

Desde la raíz del repo (reutiliza `target/` y el runtime de CEF ya descargado):

```powershell
scripts\build.cmd build --release --manifest-path experiments\egui-shell\Cargo.toml --target-dir target
.\target\release\egui-shell.exe
```

Variables de entorno:

- `JUPITER_START_URL`: URL inicial (por defecto `https://example.org/`).
- `JUPITER_CDP_PORT`: puerto CDP (por defecto `9222`; `0` lo apaga).

## Mediciones (Windows 11 / Victus, release, 2026-12-18)

Mismo método que `docs/BENCHMARK.md`: `scripts\bench.ps1 -Name egui-shell`, ventana de 15 s en
reposo y 20 s en YouTube 4K; working set y memoria privada sumados; CPU en % de los 12 hilos
lógicos y equivalente en núcleos. Ventana 1200×780 DIP a 125 % de escala.

| Escenario | Procesos | WS | Privada | CPU (núcleo) | Notas |
|---|---:|---:|---:|---:|---|
| Reposo, página interna simple | 5 | 334 MiB | 228 MiB | ~0,00 | 0,03 % total; UI event-driven (duerme sin frames) |
| YouTube 4K60 AV1 forzado por CDP | 8 | 1331 MiB | 1151 MiB | 0,84 | 0 frames perdidos en la ventana; AV1 `powerEfficient=true` |

Comparativa con CEF Views (mismo equipo, `docs/BENCHMARK.md`):

| Métrica | CEF Views | Spike egui + OSR | Diferencia |
|---|---:|---:|---:|
| Reposo: procesos / WS / privada | 5 / 293 / 184 MiB | 5 / 334 / 228 MiB | +41 / +44 MiB |
| Reposo: CPU | 0,02 núcleo | ~0,00 núcleo | igual (ambos mínimos) |
| YouTube 4K60 AV1: procesos / WS | 7 / 1295 MiB | 8 / 1331 MiB | +1 proc / +36 MiB |
| YouTube 4K60 AV1: CPU | 0,23–0,25 núcleo | **0,84 núcleo** | **~3,4×** |

El sobrecoste de CPU en vídeo está en el proceso browser: **13,33 s de 16,7 s** de CPU total de
la ventana (copia `on_paint` BGRA→RGBA + subida/actualización de textura egui + swap de la
ventana), frente a 0,17 s en CEF Views. La decodificación AV1 por hardware sigue activa
(`mediaCapabilities`: `powerEfficient=true`), por lo que el 4K se ve fluido (0 frames perdidos),
pero el peaje de composición OSR en software triplica el CPU.

## Validación manual de entrada

- Clic: evento `click` recibido en la página con coordenadas DIP correctas (`clientX=473`,
  `clientY=238` al clicar en el centro de la vista).
- Rueda: mueve `window.scrollY` en una página larga (`rust-lang.org`).
- Teclado: clic en el buscador de Wikipedia, texto `rust` + Enter → navega a
  `https://en.wikipedia.org/wiki/Rust`.
- Navegación por chips de marcadores (`https://github.com/`), título/URL de la pestaña
  actualizados y barra de direcciones sincronizada.

## Capturas

- [`captures/antes-cef-views.png`](captures/antes-cef-views.png): Jupiter actual (CEF Views).
- [`captures/egui-shell-wikipedia.png`](captures/egui-shell-wikipedia.png): spike con Wikipedia.
- [`captures/egui-shell-youtube-4k.png`](captures/egui-shell-youtube-4k.png): spike con YouTube 4K60.

## Decisión recomendada

**No migrar todavía a OSR en software.** El aspecto mejora claramente y la entrada es cómoda,
pero el criterio de `docs/UI-EGUI.md` exige mismo o menor consumo y 4K igual o mejor: aquí la RAM
sube ~40 MiB en reposo y el CPU de YouTube 4K pasa de ~0,24 a ~0,84 de un núcleo. Se recomienda
mantener **CEF Views** y pulir la barra nativa + las páginas internas HTML (que ya se pueden
estilizar al 100 %). Si se quisiera insistir en egui, el siguiente paso sería OSR acelerado con
textura compartida (`accelerated_osr` + wgpu), que es bastante más complejo y no garantiza bajar
del coste actual.
