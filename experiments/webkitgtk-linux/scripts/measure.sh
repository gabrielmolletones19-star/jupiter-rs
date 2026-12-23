#!/usr/bin/env bash
# Mide procesos, PSS/RSS/privada y CPU de la PoC WebKitGTK (Linux).
#
# Uso:
#   scripts/measure.sh [--url URL] [--seconds N] [--settle N] [--bin RUTA] [--label TEXTO]
#                      [--hw-accel auto|always|never] [--no-cosmetic]
#                      [--maximized] [--fullscreen]
#
# La app se lanza con --temp-profile y un --log temporal; se identifican todos los
# procesos de WebKit (app y sus hijos: WebProcess/NetworkProcess/...) por árbol de PPid
# en /proc, y se suman sus métricas. Los procesos de WebKit no incluyen el perfil en
# su línea de comandos, por eso se usa el árbol de procesos y no un grep de argumentos.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
BIN="$ROOT_DIR/target/release/jupiter-webkitgtk-poc"
URL=""
SECONDS_WINDOW=10
SETTLE=4
LABEL="escenario"
KEEP=0
HW_ACCEL=""
NO_COSMETIC=0
MAXIMIZED=0
FULLSCREEN=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --url) URL="${2:?falta URL}"; shift 2 ;;
    --seconds) SECONDS_WINDOW="${2:?falta segundos}"; shift 2 ;;
    --settle) SETTLE="${2:?falta segundos de asentamiento}"; shift 2 ;;
    --bin) BIN="${2:?falta ruta del binario}"; shift 2 ;;
    --label) LABEL="${2:?falta etiqueta}"; shift 2 ;;
    --hw-accel) HW_ACCEL="${2:?falta modo}"; shift 2 ;;
    --no-cosmetic) NO_COSMETIC=1; shift ;;
    --maximized) MAXIMIZED=1; shift ;;
    --fullscreen) FULLSCREEN=1; shift ;;
    --keep) KEEP=1; shift ;;
    -h|--help)
      sed -n '2,13p' "$0"; exit 0 ;;
    *) echo "opción desconocida: $1" >&2; exit 2 ;;
  esac
done

if [[ ! -x "$BIN" ]]; then
  echo "No existe o no es ejecutable: $BIN" >&2
  echo "Compila antes: cargo build --release --manifest-path experiments/webkitgtk-linux/Cargo.toml" >&2
  exit 1
fi

command -v awk >/dev/null || { echo "falta awk" >&2; exit 1; }
command -v sed >/dev/null || { echo "falta sed" >&2; exit 1; }
CLK_TCK="$(getconf CLK_TCK 2>/dev/null || echo 100)"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/jupiter-wk-bench.XXXXXX")"
LOG="$TMP/app.log"

ARGS=(--temp-profile --log "$LOG")
if [[ -n "$URL" ]]; then
  ARGS+=(--url "$URL")
fi
if [[ -n "$HW_ACCEL" ]]; then
  ARGS+=(--hw-accel "$HW_ACCEL")
fi
if [[ "$NO_COSMETIC" -eq 1 ]]; then
  ARGS+=(--no-cosmetic)
fi
if [[ "$MAXIMIZED" -eq 1 ]]; then
  ARGS+=(--maximized)
fi
if [[ "$FULLSCREEN" -eq 1 ]]; then
  ARGS+=(--fullscreen)
fi

echo "[bench] label=$LABEL url=${URL:-fixture-interno} segundos=$SECONDS_WINDOW settle=$SETTLE"
"$BIN" "${ARGS[@]}" >"$TMP/stdout.txt" 2>"$TMP/stderr.txt" &
APP_PID=$!

cleanup() {
  if kill -0 "$APP_PID" 2>/dev/null; then
    kill -TERM "$APP_PID" 2>/dev/null || true
    for _ in $(seq 1 30); do
      kill -0 "$APP_PID" 2>/dev/null || break
      sleep 0.1
    done
    kill -KILL "$APP_PID" 2>/dev/null || true
  fi
  if [[ "$KEEP" -eq 0 ]]; then
    rm -rf "$TMP"
  else
    echo "[bench] conservado: $TMP"
  fi
}
trap cleanup EXIT

# --- Esperar LOAD_FINISHED en el log y medir arranque interno (ms del log) ---
STARTUP_MS="NA"
for _ in $(seq 1 600); do
  if grep -q 'LOAD_FINISHED' "$LOG" 2>/dev/null; then
    break
  fi
  if ! kill -0 "$APP_PID" 2>/dev/null; then
    echo "[bench] la app terminó antes de LOAD_FINISHED; log:" >&2
    cat "$LOG" >&2 || true
    exit 1
  fi
  sleep 0.05
done

start_ms="$(sed -n 's/^\[+ *\([0-9][0-9]*\) ms\] INICIO.*/\1/p' "$LOG" | head -n1 || true)"
end_ms="$(sed -n 's/^\[+ *\([0-9][0-9]*\) ms\] LOAD_FINISHED.*/\1/p' "$LOG" | head -n1 || true)"
if [[ -n "$start_ms" && -n "$end_ms" ]]; then
  STARTUP_MS=$((end_ms - start_ms))
fi

sleep "$SETTLE"

# Lista recursiva de PIDs hijos de APP_PID leyendo /proc/<pid>/stat (campo 4 = ppid).
descendants() {
  awk -v root="$APP_PID" '
    BEGIN {
      for (p = 1; p < ARGC; p++) {
        pid = ARGV[p]
        f = "/proc/" pid "/stat"
        if ((getline line < f) > 0) {
          sub(/^.*\) /, "", line)
          split(line, fld, " ")
          ppid[pid] = fld[2]
          all[++n] = pid
        }
        close(f)
      }
      if (root in ppid) result[root] = 1
      changed = 1
      while (changed) {
        changed = 0
        for (i = 1; i <= n; i++) {
          p = all[i]
          if (!(p in result) && (ppid[p] in result)) {
            result[p] = 1
            changed = 1
          }
        }
      }
      for (p in result) print p
    }' $(ls -d /proc/[0-9]* 2>/dev/null | sed 's#^/proc/##' | tr '\n' ' ')
}

read -r -a PIDS <<<"$(descendants | tr '\n' ' ')"
if [[ ${#PIDS[@]} -eq 0 ]]; then
  echo "[bench] sin PIDs vivos (¿cerró la app?)" >&2
  cat "$LOG" >&2 || true
  exit 1
fi

pss_kb=0; rss_kb=0; priv_kb=0
for pid in "${PIDS[@]}"; do
  roll="/proc/$pid/smaps_rollup"
  [[ -r "$roll" ]] || continue
  vals="$(awk '
    /^Pss:/ { pss += $2 }
    /^Rss:/ { rss += $2 }
    /^Private_Clean:/ { priv += $2 }
    /^Private_Dirty:/ { priv += $2 }
    END { printf "%d %d %d", pss, rss, priv }' "$roll")"
  read -r a b c <<<"$vals"
  pss_kb=$((pss_kb + a)); rss_kb=$((rss_kb + b)); priv_kb=$((priv_kb + c))
done

cpu_ticks() {
  local total=0
  for pid in "$@"; do
    local stat="/proc/$pid/stat"
    [[ -r "$stat" ]] || continue
    local t
    t="$(awk '{ sub(/^.*\) /, ""); split($0, f, " "); print f[12] + f[13] }' "$stat" 2>/dev/null || echo 0)"
    total=$((total + t))
  done
  echo "$total"
}

TICKS0="$(cpu_ticks "${PIDS[@]}")"
sleep "$SECONDS_WINDOW"
read -r -a PIDS2 <<<"$(descendants | tr '\n' ' ')"
TICKS1="$(cpu_ticks "${PIDS2[@]}")"
# Si aparecieron procesos nuevos, sumar también sus métricas actuales.
for pid in "${PIDS2[@]}"; do
  if [[ ! " ${PIDS[*]} " =~ " $pid " ]]; then
    roll="/proc/$pid/smaps_rollup"
    [[ -r "$roll" ]] || continue
    vals="$(awk '
      /^Pss:/ { pss += $2 }
      /^Rss:/ { rss += $2 }
      /^Private_Clean:/ { priv += $2 }
      /^Private_Dirty:/ { priv += $2 }
      END { printf "%d %d %d", pss, rss, priv }' "$roll")"
    read -r a b c <<<"$vals"
    pss_kb=$((pss_kb + a)); rss_kb=$((rss_kb + b)); priv_kb=$((priv_kb + c))
  fi
done

cpu_pct_one_core="$(awk -v d="$((TICKS1 - TICKS0))" -v hz="$CLK_TCK" -v s="$SECONDS_WINDOW" \
  'BEGIN { if (d < 0) d = 0; printf "%.1f", (d / hz) / s * 100 }')"

mib() { awk -v kb="$1" 'BEGIN { printf "%.1f", kb / 1024 }'; }

printf '\n[bench] RESULTADO label=%s\n' "$LABEL"
printf '  procesos: %d\n' "${#PIDS2[@]}"
printf '  PSS: %.1f MiB  (RSS sumado: %.1f MiB, privada: %.1f MiB)\n' "$(mib "$pss_kb")" "$(mib "$rss_kb")" "$(mib "$priv_kb")"
printf '  CPU ventana %ss: %s %% de un núcleo\n' "$SECONDS_WINDOW" "$cpu_pct_one_core"
printf '  arranque interno (INICIO -> LOAD_FINISHED): %s ms\n' "$STARTUP_MS"
printf '  pids: %s\n' "${PIDS2[*]}"

# Detalle por proceso (útil para ver WebProcess/NetworkProcess)
echo "  detalle:"
for pid in "${PIDS2[@]}"; do
  comm="$(cat "/proc/$pid/comm" 2>/dev/null || echo '?')"
  p="$(awk '/^Pss:/ { print $2; exit }' "/proc/$pid/smaps_rollup" 2>/dev/null || echo 0)"
  printf '    %-8s %-22s PSS=%.1f MiB\n' "$pid" "$comm" "$(mib "${p:-0}")"
done

# Cierre limpio
kill -TERM "$APP_PID" 2>/dev/null || true
for _ in $(seq 1 50); do kill -0 "$APP_PID" 2>/dev/null || break; sleep 0.1; done
wait "$APP_PID" 2>/dev/null || true
sleep 0.3
leftovers="$(descendants 2>/dev/null | wc -l || true)"
echo "  procesos vivos tras cerrar: ${leftovers:-0}"
