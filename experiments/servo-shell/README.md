# Laboratorio Servo (`experiments/servo-shell`)

> Rama experimental, **no se mergea a `master`**. Plan general: [`docs/PLAN-RAMAS.md`](../../docs/PLAN-RAMAS.md).
> Estado: **creada 2026-12-19 — S0 pendiente** (aún sin código de integración).

## Objetivo

Probar un backend de motor **Servo** en Rust sin frenar el Jupiter principal (CEF/Chromium) ni
prometer compatibilidad que todavía no tiene. Sirve para:

- medir de verdad cuánta RAM/CPU/arranque/tamaño ahorra un shell Rust + Servo frente a CEF;
- preparar la capa de motor agnóstica y reutilizar el núcleo Rust (config, sesión, historial,
  marcadores, Escudos con `adblock-rust`, Memory Saver/`page_state`, páginas internas);
- aprender qué le falta a Servo para nuestras webs críticas.

## Contexto (dic-2026)

- **Servo está activo**: `servo/servo`, releases mensuales (v0.7 oct, v0.8 nov, **v0.9.0
  11-dic-2026**); mejoras recientes de Embedding API/WebDriver, Google Docs ya carga.
- **Verso archivado** (oct-2025): no se usa como base; sus aportes están en Servo.
- Servo **no es 100 % Rust**: SpiderMonkey (JS) es C++; códecs/GPU/drivers son del sistema.
- Servo tiene política upstream **“No AI”** para contribuciones; usar Servo como dependencia
  es otra cosa, pero no mandar parches generados por IA a su repo.
- Otros activos para seguir, no integrar aún: Blitz (HTML/CSS Rust), Nova (JS Rust),
  Ladybird (navegador independiente).

## Línea base a batir (CEF actual)

| Escenario CEF | Procesos | Memoria | CPU | Fuente |
|---|---:|---:|---:|---|
| Linux/Xvfb nueva pestaña (reposo) | 6 | ~430–480 MiB PSS / ~314–333 privada | 0,5–4 % de 1 núcleo* | `docs/BENCHMARK.md` |
| Windows/Victus nueva pestaña (reposo) | 5 | ~293–320 MB WS / 184–217 privada | 0,02 de un núcleo | `docs/BENCHMARK.md` |
| DevTools abierto (CEF) | +1 | +~120–186 MiB PSS | — | `docs/BENCHMARK.md` |

\* En Xvfb el cursor parpadeante del buscador de la nueva pestaña pesa varios puntos; la
página Juegos en reposo midió 0,5–0,6 %. No comparar CPU Xvfb con display real.

Objetivo orientativo de la puerta a “modo ligero”: **≥30 % menos RAM/PSS y procesos** que CEF
en la misma máquina, sin empeorar CPU/1080p, y pasar la matriz de webs de lectura/docs.

## Hitos

- [ ] **S0 — Entorno y shell mínimo (Linux)**
  - Compilar Servo 0.9.x (dependencia/embebido o shell mínimo) con toolchain C++ de
    SpiderMonkey; documentar build y versión fijada.
  - Abrir ventana con página local y HTTP (`127.0.0.1`), título/scroll/entrada básica.
  - Medir: tiempo de build, tamaño binario, arranque, procesos, PSS/privada, CPU en reposo.
  - Salida: comandos reproducibles y tabla numérica en `docs/BENCHMARK.md` al promover hallazgos.
- [ ] **S1 — Navegación**
  - Varias pestañas/ventanas, atrás/adelante/recargar, barra de dirección, teclado/scroll,
    páginas internas `data:` o locales; medir 1 y 3 pestañas.
- [ ] **S2 — Núcleo Rust compartido**
  - Interfaz de motor (`EngineBackend`) fuera de CEF y backend Servo.
  - Reutilizar `config`, `session`, `history`, `bookmarks`, `shields` (`adblock-rust`),
    `page_state`, `page_theme`, paleta y juegos.
- [ ] **S3 — Matriz de compatibilidad**
  - Local, Wikipedia, GitHub, Hacker News, Google Docs, YouTube 1080p, formularios/login.
  - Registrar fallos y causa (CSS/JS/red/medios); sin esta matriz no hay promoción.
- [ ] **S4 — Medios/GPU**
  - GStreamer/FFmpeg/VA-API en Linux; Media Foundation/DXVA en Windows; H.264/AAC;
    DRM/Widevine (probablemente fuera de alcance). Evaluar modo ligero vs aspiraciones.

## Diseño previsto

- **No** reescribir la UI nativa de `master` todavía: primero aislar lógica y medir.
- Shell del lab: ventana mínima (winit + egui/Slint/GTK o shell de Servo) y más adelante
  evaluar tema oscuro/tarjetas; el spike `experiments/egui-shell` dejó claro que OSR software
  con CEF es caro, pero aquí no habría CEF.
- Núcleo compartido en Rust; datos de usuario en `<data_dir>` (`config.txt`, `history.txt`,
  `bookmarks.txt`, `lists-v2.txt`/`shields`) con los mismos formatos documentados.
- Medición y pruebas con el protocolo de `docs/PLAN-RAMAS.md` §6 (Xvfb aislado para UI).

## Riesgos / límites

- Compatibilidad web real (Blink/V8 es el estándar de facto), DRM/Widevine, códecs,
  YouTube, DevTools/CDP limitado, accesibilidad/IME, sandbox multiproceso.
- Extensiones Chrome siguen siendo imposibles (igual que en CEF 158).
- Cambios de API mensuales de Servo → fijar versión y mantener el backend aislado.
- No se compila/probará en Windows hasta que Linux S0–S1 estén estables.

## Bitácora

- **2026-12-19**: rama creada desde `docs/plan-ramas-servo`; plan y línea base definidos.
  Próximo paso: S0 (entorno Servo 0.9.x + shell mínimo + primera medición).
