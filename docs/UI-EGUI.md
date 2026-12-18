# Interfaz: rediseño estilo OpenCode / ytm-rs (notas y enlaces guardados)

Objetivo de Gabriel: que Jupiter Rust se vea moderno (oscuro translúcido, tarjetas/botones
redondeados, buena tipografía, pills/chips) como **OpenCode** y **ytm-rs**, manteniendo
**Chromium/CEF** como motor y sin disparar RAM/CPU/GPU.

Referencia: **ytm-rs** es Rust + **egui** + rodio, sin navegador embebido (usa la API web de
YouTube Music); por eso pesa ~40 MB (≈130 MB reproduciendo) y puede dibujar esa UI.
Nosotros llevamos Chromium: los ~300 MB base son del motor, no de la barra.

## Decisión y plan

1. **Spike medido antes de migrar** (rama `experiments/egui-shell`, sin tocar `master`):
   - eframe/egui 0.38 + CEF en modo **windowless (OSR)**: `RenderHandler`/textura + reenvío de
     teclado/ratón/rueda/foco a `BrowserHost`.
   - Barra/pestañas con egui usando `modern-egui` (tema oscuro moderno, tokens, cards, botones)
     y vectores propios o `egui-phosphor`.
   - Medir con `scripts/bench.ps1` / `bench.sh`: RAM y procesos en reposo, CPU en reposo,
     YouTube 4K (frames perdidos, CPU), scroll/input y aspecto.
2. **Criterio para migrar**: mismo o menor consumo en reposo, vídeo 4K igual o mejor que CEF Views,
   input cómodo y aspecto claramente mejor. Si OSR rompe la decodificación GPU o sube mucho el
   consumo, **no se migra**: se queda CEF Views + pulido de páginas internas y barra nativa.
3. **Tope actual de CEF Views**: `ViewDelegate` no tiene `on_paint`; los widgets nativos no
   permiten radios de esquina ni blur. Solo se pueden pulir colores/espaciado/iconos y el
   DWM (título oscuro y esquinas Win11). Las páginas internas (HTML) sí se pueden estilizar
   al 100 % al look ytm-rs/OpenCode sin coste extra de procesos.

## Enlaces y documentación (guardados)

- **egui_mcp (0.4.0)** — servidor MCP que maneja una app egui viva por el protocolo
  `egui_inspection` (AccessKit): árbol de widgets, clic/teclado/scroll/drag, screenshot,
  resize, esperar a que la UI se estabilice.
  - Docs: https://docs.rs/egui_mcp/latest/egui_mcp/
  - Crate/instrucciones: https://docs.rs/crate/egui_mcp/latest
  - Depende de egui `^0.38`, `egui_inspection ^0.38`, `rmcp`.
- **egui_inspection (0.38)** — base del protocolo y plugin `InspectionPlugin` para eframe.
  - Docs: https://docs.rs/egui_inspection/latest/egui_inspection/
  - Uso en la app:
    1. Activar la feature de inspección de eframe: `cargo run --features eframe/inspection`
       (o `--features inspection`).
    2. Lanzar con la variable de entorno: `EGUI_INSPECTION=1` (true) o
       `EGUI_INSPECTION=127.0.0.1:5719` (dirección de bind).
    3. Instalar el MCP: `cargo install --git https://github.com/rerun-io/egui_crates egui_mcp`
    4. Registrar el servidor MCP local `egui-mcp` en el agente (en Claude Code:
       `claude mcp add egui egui-mcp`; en OpenCode, configuración de MCP local equivalente;
       en Codex `~/.codex/config.toml`: `[mcp_servers.egui] command = "egui-mcp"`).
    5. Con la app viva: `ui_attach` y usar las herramientas (`ui_widget_tree`, clicks,
       screenshots…). **Solo loopback** (`127.0.0.1`), nunca exponer a red (no tiene auth).
  - Sin `EGUI_INSPECTION` (o a 0/false) la inspección queda apagada (seguro en producción).
  - Los screenshots requieren ventana visible/no oculta; el árbol e input funcionan en segundo plano.
- **modern-egui (0.3.0)** — tema oscuro/claro moderno y helpers para egui **0.38**:
  `theme::apply(&ctx)` una vez, paletas personalizables (`theme::apply_with`), tokens de
  tipografía/espaciado/radios/controles, cards, botones (primary/secondary/ghost/danger),
  inputs, layouts (`halign`, `hdistribute`). Iconos con `egui-phosphor`.
  - Docs: https://docs.rs/modern-egui/latest/modern_egui/
  - Crate: https://docs.rs/crate/modern-egui/latest
  - Requiere Rust 1.95+ (mismo MSRV que egui 0.38); API temprana (puede cambiar).
- **egui-components (0.3.0)** + repo — librería de componentes estilo `gpui-component`
  (TitleBar, Tabs, Card, Sidebar, Button, Input, Switch, Tag, Tooltip, List, Table…).
  - Docs: https://docs.rs/egui-components/latest/egui_components/
  - Repo: https://github.com/March-mitsuki/egui_component
  - ⚠️ Depende de **egui ^0.35** (no 0.38): antes de usarla hay que ver si existe versión
    compatible con 0.38, portar/parchear o usar `modern-egui` + widgets propios.
- **egui-phosphor** — fuente de iconos para egui (recomendada por modern-egui):
  https://docs.rs/egui-phosphor
- **ytm-rs** (referencia visual, Rust + egui + rodio):
  https://github.com/grapedjuice/ytm-rs

## MCPs / Rust

- Los MCP de arriba (`egui_mcp`) sirven **solo si la interfaz es egui**; junto con
  `egui_inspection` permiten al agente probar la UI en vivo. Un MCP de Rust (docs/rust-analyzer)
  es opcional: ya compilamos, corremos `cargo test` y leemos docs locales.
- Si Musul/Yeison quieren aportar aquí: montar el MCP `egui_mcp` en OpenCode y prototipar el
  spike OSR en `experiments/egui-shell`; documentar medidas en `docs/BENCHMARK.md`.

## Estado

- [x] Cerrar bloque Memory Saver v2 / Fase 6 y commitear (PR #2 mergeado en `master`, `ce19fc5`).
- [x] Spike `experiments/egui-shell` (eframe 0.38.1 + CEF OSR software + `modern-egui` 0.3.0) en la rama `experiments/egui-shell`: render, input (clic, rueda, teclado), medidas y capturas.
- [x] Medir y decidir migración vs CEF Views pulido: **no migrar a OSR software**. Medido en Windows/Victus: reposo 334 MiB WS / 228 privada (vs 293/184) y YouTube 4K60 AV1 0,84 núcleo (vs 0,23–0,25) con 8 procesos (vs 7); el sobrecoste es la copia OSR + textura egui. Detalle en `experiments/egui-shell/README.md` (rama `experiments/egui-shell`) y en esta sección de `docs/BENCHMARK.md`.
- [x] Rediseño visual final en **CEF Views** (rama `feat/rediseno-cef-views`): paleta oscura OpenCode/ytm-rs en la barra nativa con hover/espaciado, DWM oscuro y esquinas Win11 (`win_chrome.rs`), y páginas internas rediseñadas con tokens comunes (`page_theme.rs`): nueva pestaña con tarjetas, historial/marcadores con badges y búsqueda, ajustes con tarjetas y pills. Capturas antes/después en [`docs/capturas/`](capturas/): `antes-cef-views.png`, `despues-nueva-pestana.png`, `despues-historial.png`, `despues-marcadores.png`, `despues-ajustes.png`. Medido: 5 procesos / 304 MiB WS / 200 privada / 0,01 núcleo en reposo (+11 MiB por la página interna, mismo proceso y CPU).
