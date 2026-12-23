#!/usr/bin/env bash
# Compila y prueba la PoC WebKitGTK en Linux y deja el resumen en RESULTADOS-LINUX.md.
#
# Hace, en orden:
#   1) cargo build --release --locked (crate experiments/webkitgtk-linux)
#   2) smoke test con --temp-profile y --smoke N (autocierre limpio) bajo `timeout`
#      sobre la URL o la fixture indicada
#   3) medición con scripts/measure.sh (procesos, PSS/RSS/privada, CPU, arranque, cierre)
#   4) añade un bloque con fecha, entorno y resultado a RESULTADOS-LINUX.md
#
# Uso:
#   scripts/run-linux.sh [--fixture | --http-fixture | --url URL] [opciones]
#
# Opciones:
#   --fixture              Usa la fixture interna embebida (por defecto).
#   --http-fixture         Sirve pages/ con python3 en 127.0.0.1:8799 y usa fixture.html.
#   --url URL              Prueba una URL real (p. ej. https://example.com/ o YouTube).
#   --label TEXTO          Etiqueta del escenario (por defecto se deduce de URL/modo).
#   --smoke SEGUNDOS       Autocierre del smoke test (por defecto 15; el binario usa --smoke).
#   --seconds SEGUNDOS     Ventana de medición de measure.sh (por defecto 10).
#   --settle SEGUNDOS      Asentamiento antes de medir (por defecto 4).
#   --hw-accel MODO        auto|always|never (por defecto auto).
#   --no-cosmetic          Desactiva el script cosmético de prueba.
#   --maximized            Arranca maximizada.
#   --fullscreen           Arranca en pantalla completa.
#   --notes "TEXTO"        Nota libre para el resumen.
#   -h, --help             Muestra esta ayuda.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
OUT_FILE="$ROOT_DIR/RESULTADOS-LINUX.md"
BIN="$ROOT_DIR/target/release/jupiter-webkitgtk-poc"

MODE="fixture"
URL=""
LABEL=""
SMOKE=15
SECONDS_WINDOW=10
SETTLE=4
HW_ACCEL="auto"
NO_COSMETIC=0
MAXIMIZED=0
FULLSCREEN=0
NOTES=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --fixture) MODE="fixture"; URL=""; shift ;;
    --http-fixture) MODE="http-fixture"; shift ;;
    --url) MODE="url"; URL="${2:?falta URL}"; shift 2 ;;
    --label) LABEL="${2:?falta etiqueta}"; shift 2 ;;
    --smoke) SMOKE="${2:?faltan segundos}"; shift 2 ;;
    --seconds) SECONDS_WINDOW="${2:?faltan segundos}"; shift 2 ;;
    --settle) SETTLE="${2:?faltan segundos}"; shift 2 ;;
    --hw-accel) HW_ACCEL="${2:?falta modo}"; shift 2 ;;
    --no-cosmetic) NO_COSMETIC=1; shift ;;
    --maximized) MAXIMIZED=1; shift ;;
    --fullscreen) FULLSCREEN=1; shift ;;
    --notes) NOTES="${2:?falta texto}"; shift 2 ;;
    -h|--help)
      sed -n '2,28p' "$0"
      exit 0
      ;;
    *)
      echo "opción desconocida: $1 (usa --help)" >&2
      exit 2
      ;;
  esac
done

case "$HW_ACCEL" in
  auto|always|never) ;;
  *) echo "--hw-accel debe ser auto|always|never" >&2; exit 2 ;;
esac

# Cargo puede estar en ~/.cargo/bin sin estar en PATH.
CARGO_BIN="${CARGO:-}"
if [[ -z "$CARGO_BIN" ]]; then
  if command -v cargo >/dev/null 2>&1; then
    CARGO_BIN="$(command -v cargo)"
  elif [[ -x "$HOME/.cargo/bin/cargo" ]]; then
    CARGO_BIN="$HOME/.cargo/bin/cargo"
  else
    echo "No encuentro cargo. Instala Rust o añade ~/.cargo/bin al PATH." >&2
    exit 1
  fi
fi

if ! command -v timeout >/dev/null 2>&1; then
  echo "Falta el comando timeout (coreutils). Instálalo antes de continuar." >&2
  exit 1
fi
if [[ ! -f "$SCRIPT_DIR/measure.sh" ]]; then
  echo "Falta $SCRIPT_DIR/measure.sh" >&2
  exit 1
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/jupiter-wk-run.XXXXXX")"
HTTP_PID=""

cleanup() {
  if [[ -n "$HTTP_PID" ]] && kill -0 "$HTTP_PID" 2>/dev/null; then
    kill "$HTTP_PID" 2>/dev/null || true
  fi
  rm -rf "$TMP"
}
trap cleanup EXIT

if [[ "$MODE" == "http-fixture" ]]; then
  if ! command -v python3 >/dev/null 2>&1; then
    echo "Falta python3 para --http-fixture; usa --fixture." >&2
    exit 1
  fi
  python3 -m http.server 8799 --bind 127.0.0.1 --directory "$ROOT_DIR/pages" >"$TMP/http.log" 2>&1 &
  HTTP_PID=$!
  URL="http://127.0.0.1:8799/fixture.html"
  sleep 0.6
fi

if [[ -z "$LABEL" ]]; then
  case "$MODE" in
    fixture) LABEL="fixture interno" ;;
    http-fixture) LABEL="fixture HTTP" ;;
    url) LABEL="url: $URL" ;;
  esac
fi

# --- Entorno para el resumen (no inventa nada: lee lo que hay en el equipo) ---
FECHA="$(date '+%Y-%m-%d %H:%M:%S %Z')"
DISTRO="$(sed -n 's/^PRETTY_NAME=//p' /etc/os-release 2>/dev/null | tr -d '"' | head -n1 || true)"
DISTRO="${DISTRO:-desconocida}"
KERNEL="$(uname -srm)"
WK_VER="$(pkg-config --modversion webkit2gtk-4.1 2>/dev/null || echo 'no detectado')"
GTK_VER="$(pkg-config --modversion gtk+-3.0 2>/dev/null || echo 'no detectado')"
CARGO_VER="$("$CARGO_BIN" --version 2>/dev/null || echo '?')"
RUSTC_BIN="rustc"
if ! command -v rustc >/dev/null 2>&1 && [[ -x "$HOME/.cargo/bin/rustc" ]]; then
  RUSTC_BIN="$HOME/.cargo/bin/rustc"
fi
RUSTC_VER="$("$RUSTC_BIN" --version 2>/dev/null || echo '?')"
CODECS=""
if command -v gst-inspect-1.0 >/dev/null 2>&1; then
  CODECS="$(gst-inspect-1.0 2>/dev/null | grep -oE '(avdec_h264|avdec_aac|openh264|vp9dec|av1dec|dav1d|vaapidecodebin|vah264dec|vavp9dec|vah265dec|faad|aacparse)' | sort -u | tr '\n' ' ' || true)"
fi
CODECS="${CODECS:-ninguno detectado (instala gstreamer1.0-libav/plugins-bad/ugly/vaapi)}"
GPU=""
if command -v glxinfo >/dev/null 2>&1; then
  GPU="$(glxinfo -B 2>/dev/null | grep -E 'OpenGL renderer|OpenGL version' | tr '\n' ';' || true)"
fi
if [[ -z "$GPU" ]]; then
  GPU="glxinfo no disponible o sin X11"
fi
if compgen -G "/dev/dri/renderD*" >/dev/null 2>&1; then
  GPU="$GPU · render nodes: $(ls /dev/dri/renderD* 2>/dev/null | tr '\n' ' ')"
fi

echo "[run-linux] fecha: $FECHA"
echo "[run-linux] distro: $DISTRO · $KERNEL"
echo "[run-linux] webkit2gtk-4.1: $WK_VER · gtk+-3.0: $GTK_VER · $RUSTC_VER / $CARGO_VER"
echo "[run-linux] escenario: $LABEL (${URL:-fixture interno embebido})"

# Asegura que exista el archivo de resultados con una cabecera mínima.
if [[ ! -f "$OUT_FILE" ]]; then
  cat >"$OUT_FILE" <<'EOF'
# Resultados en Linux — PoC WebKitGTK (experimental)

Plantilla generada por `scripts/run-linux.sh`. Las cifras solo valen si salen de una
ejecución real en Linux; no se rellenan a mano desde Windows.

EOF
fi

APP_EXTRA=()
if [[ "$HW_ACCEL" != "auto" ]]; then APP_EXTRA+=(--hw-accel "$HW_ACCEL"); fi
if [[ "$NO_COSMETIC" -eq 1 ]]; then APP_EXTRA+=(--no-cosmetic); fi
if [[ "$MAXIMIZED" -eq 1 ]]; then APP_EXTRA+=(--maximized); fi
if [[ "$FULLSCREEN" -eq 1 ]]; then APP_EXTRA+=(--fullscreen); fi

# --- 1) Compilar ---
echo "[run-linux] compilando: cargo build --release --locked (puede tardar)..."
if ! "$CARGO_BIN" build --release --locked --manifest-path "$ROOT_DIR/Cargo.toml"; then
  echo "[run-linux] ERROR: falló la compilación; revisa la salida de cargo de arriba." >&2
  {
    echo ""
    echo "---"
    echo ""
    echo "## Ejecución $FECHA — BUILD FALLÓ"
    echo ""
    echo "- **Etiqueta:** $LABEL"
    echo "- **Entorno:** \`$DISTRO\` · \`$KERNEL\`"
    echo "- **webkit2gtk-4.1:** $WK_VER · **gtk+-3.0:** $GTK_VER"
    echo "- **Rust/Cargo:** $RUSTC_VER / $CARGO_VER"
    echo "- **Resultado:** \`cargo build --release --locked\` falló (ver salida de cargo)."
    echo "- **Notas:** ${NOTES:-—}"
    echo ""
    echo "**Pendiente:** corregir build/API y volver a ejecutar \`scripts/run-linux.sh\`."
  } >>"$OUT_FILE"
  echo "[run-linux] anotado el fallo en $OUT_FILE" >&2
  exit 1
fi
if [[ ! -x "$BIN" ]]; then
  echo "[run-linux] ERROR: no se generó el binario $BIN" >&2
  exit 1
fi
BIN_BYTES="$(stat -c %s "$BIN" 2>/dev/null || echo '?')"
echo "[run-linux] build OK: $BIN ($BIN_BYTES bytes)"

# --- 2) Smoke test con --smoke y timeout externo ---
SMOKE_LOG="$TMP/smoke.log"
SMOKE_ARGS=(--temp-profile --smoke "$SMOKE" --log "$SMOKE_LOG")
if [[ -n "$URL" ]]; then SMOKE_ARGS+=(--url "$URL"); fi
if [[ ${#APP_EXTRA[@]} -gt 0 ]]; then SMOKE_ARGS+=("${APP_EXTRA[@]}"); fi
HARD_TIMEOUT=$((SMOKE + 25))
echo "[run-linux] smoke: timeout ${HARD_TIMEOUT}s · app --smoke ${SMOKE}s · perfil temporal"
set +e
timeout --signal=TERM --kill-after=5s "${HARD_TIMEOUT}s" "$BIN" "${SMOKE_ARGS[@]}" >"$TMP/smoke.out" 2>"$TMP/smoke.err"
SMOKE_RC=$?
set -e

SMOKE_OK=0
if [[ "$SMOKE_RC" -eq 0 ]] && grep -q 'LOAD_FINISHED' "$SMOKE_LOG" 2>/dev/null && grep -q 'SALIDA' "$SMOKE_LOG" 2>/dev/null; then
  SMOKE_OK=1
  SMOKE_STATUS="OK (rc=0, LOAD_FINISHED + autocierre + SALIDA)"
else
  SMOKE_STATUS="REVISAR (rc=$SMOKE_RC)"
fi
LOAD_LINE="$(grep 'LOAD_FINISHED' "$SMOKE_LOG" 2>/dev/null | tail -n1 || true)"
FAIL_LINE="$(grep 'LOAD_FAILED' "$SMOKE_LOG" 2>/dev/null | tail -n1 || true)"
UA_LINE="$(grep 'USER_AGENT' "$SMOKE_LOG" 2>/dev/null | tail -n1 || true)"
SMOKE_LINE="$(grep 'SMOKE_TIMEOUT' "$SMOKE_LOG" 2>/dev/null | tail -n1 || true)"
echo "[run-linux] smoke: $SMOKE_STATUS"
if [[ -n "$LOAD_LINE" ]]; then echo "  $LOAD_LINE"; fi
if [[ -n "$FAIL_LINE" ]]; then echo "  $FAIL_LINE"; fi
if [[ "$SMOKE_OK" -ne 1 ]]; then
  echo "[run-linux] últimas líneas de stderr del smoke:" >&2
  tail -n 25 "$TMP/smoke.err" >&2 || true
fi

# --- 3) Medición con measure.sh ---
MEASURE_ARGS=(--label "$LABEL" --seconds "$SECONDS_WINDOW" --settle "$SETTLE" --bin "$BIN")
if [[ -n "$URL" ]]; then MEASURE_ARGS+=(--url "$URL"); fi
if [[ "$HW_ACCEL" != "auto" ]]; then MEASURE_ARGS+=(--hw-accel "$HW_ACCEL"); fi
if [[ "$NO_COSMETIC" -eq 1 ]]; then MEASURE_ARGS+=(--no-cosmetic); fi
if [[ "$MAXIMIZED" -eq 1 ]]; then MEASURE_ARGS+=(--maximized); fi
if [[ "$FULLSCREEN" -eq 1 ]]; then MEASURE_ARGS+=(--fullscreen); fi
echo "[run-linux] midiendo con measure.sh (ventana ${SECONDS_WINDOW}s, settle ${SETTLE}s)..."
set +e
bash "$SCRIPT_DIR/measure.sh" "${MEASURE_ARGS[@]}" >"$TMP/measure.out" 2>"$TMP/measure.err"
MEASURE_RC=$?
set -e
cat "$TMP/measure.out" || true
if [[ "$MEASURE_RC" -ne 0 ]]; then
  echo "[run-linux] measure.sh terminó con rc=$MEASURE_RC:" >&2
  cat "$TMP/measure.err" >&2 || true
fi

# --- 4) Resumen en RESULTADOS-LINUX.md ---
{
  echo ""
  echo "---"
  echo ""
  echo "## Ejecución $FECHA"
  echo ""
  echo "- **Etiqueta:** $LABEL"
  echo "- **URL/fixture:** ${URL:-fixture interno embebido (load_html)}"
  echo "- **Opciones:** smoke=${SMOKE}s, seconds=${SECONDS_WINDOW}s, settle=${SETTLE}s, hw-accel=$HW_ACCEL, cosmetic=$([[ "$NO_COSMETIC" -eq 1 ]] && echo no || echo sí), maximized=$MAXIMIZED, fullscreen=$FULLSCREEN"
  echo "- **Notas:** ${NOTES:-—}"
  echo "- **Fecha/equipo:** $FECHA · \`$DISTRO\` · \`$KERNEL\`"
  echo "- **webkit2gtk-4.1:** $WK_VER · **gtk+-3.0:** $GTK_VER"
  echo "- **Rust/Cargo:** $RUSTC_VER / $CARGO_VER"
  echo "- **Códecs GStreamer detectados:** $CODECS"
  echo "- **GPU/render:** $GPU"
  echo "- **Build:** \`cargo build --release --locked\` OK · binario \`$BIN_BYTES\` bytes"
  echo "- **Smoke (\`--smoke $SMOKE\`, timeout ${HARD_TIMEOUT}s, perfil temporal):** $SMOKE_STATUS"
  if [[ -n "$UA_LINE" ]]; then echo "  - \`$UA_LINE\`"; fi
  if [[ -n "$LOAD_LINE" ]]; then echo "  - \`$LOAD_LINE\`"; fi
  if [[ -n "$FAIL_LINE" ]]; then echo "  - \`$FAIL_LINE\`"; fi
  if [[ -n "$SMOKE_LINE" ]]; then echo "  - \`$SMOKE_LINE\`"; fi
  echo "- **Medición (\`scripts/measure.sh\`):** rc=$MEASURE_RC"
  echo ""
  echo '```text'
  cat "$TMP/measure.out" 2>/dev/null || true
  if [[ -s "$TMP/measure.err" ]]; then
    echo "--- stderr measure.sh ---"
    cat "$TMP/measure.err"
  fi
  echo '```'
  if [[ "$SMOKE_OK" -ne 1 ]]; then
    echo ""
    echo "<details><summary>Salida de depuración del smoke (stderr)</summary>"
    echo ""
    echo '```text'
    tail -n 60 "$TMP/smoke.err" 2>/dev/null || true
    echo '```'
    echo ""
    echo "</details>"
  fi
  echo ""
  echo "**Checklist manual al probar en Linux:**"
  echo "- [ ] Fixture: \`window.__JUPITER_WK_INIT__ = sí (1)\`, \`#AC_ad\` y \`#cookie-banner\` en \`display: none\`."
  echo "- [ ] YouTube 1080p60 y 4K60: vídeo+audio, códec real en «Estadísticas para nerds», frames perdidos."
  echo "- [ ] H.264/AAC: sondas de la fixture + reproducción real (depende de plugins GStreamer)."
  echo "- [ ] RAM/CPU/procesos/arranque comparados con CEF en la misma máquina."
  echo "- [ ] F5, F11, F12, Alt+←/→ y cierre limpio con Ctrl+Q (0 procesos huérfanos)."
  echo "- [ ] DRM (Widevine) y webs reales anotadas (esperado: Widevine no de fábrica)."
  echo ""
  echo "> Cifras de esta ejecución: solo válidas en este equipo y sesión. Pendiente de revisar"
  echo "> la columna «Resultado» de la plantilla de arriba si se quiere el resumen en tabla."
} >>"$OUT_FILE"

echo "[run-linux] resumen añadido a $OUT_FILE"
if [[ "$SMOKE_OK" -eq 1 && "$MEASURE_RC" -eq 0 ]]; then
  echo "[run-linux] OK: smoke y medición completados."
  exit 0
else
  echo "[run-linux] ATENCIÓN: smoke rc=$SMOKE_RC (ok=$SMOKE_OK), measure rc=$MEASURE_RC; revisa $OUT_FILE" >&2
  exit 1
fi
