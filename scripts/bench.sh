#!/usr/bin/env bash
# Benchmark reproducible (Linux) — Jupiter Rust.
# Uso:  scripts/bench.sh 30 "YouTube 4K AV1" [nombre-proceso]
# Mide en N segundos: procesos, RSS, tiempo de CPU y su % sobre todos los hilos (docs/BENCHMARK.md).
set -euo pipefail
SECS="${1:-10}"; NOTA="${2:-}"; NAME="${3:-jupiter-rs}"
mapfile -t PIDS < <(pgrep -x "$NAME" || true)
[ "${#PIDS[@]}" -eq 0 ] && { echo "No hay procesos '$NAME'."; exit 1; }
cpu_ticks() { awk '{print $14 + $15}' "/proc/$1/stat" 2>/dev/null || echo 0; }
declare -A CPU0
for p in "${PIDS[@]}"; do CPU0[$p]=$(cpu_ticks "$p"); done
sleep "$SECS"
mapfile -t PIDS2 < <(pgrep -x "$NAME" || true)
rss_kb=0; cpu_ticks_total=0
for p in "${PIDS2[@]}"; do
  r=$(awk '/VmRSS/{print $2}' "/proc/$p/status" 2>/dev/null || echo 0); rss_kb=$((rss_kb + r))
  c=$(cpu_ticks "$p"); c0=${CPU0[$p]:-$c}; cpu_ticks_total=$((cpu_ticks_total + c - c0))
done
hz=$(getconf CLK_TCK); cores=$(nproc)
cpu_s=$(awk -v t="$cpu_ticks_total" -v h="$hz" 'BEGIN{printf "%.2f", t/h}')
pct=$(awk -v s="$cpu_s" -v n="$SECS" -v c="$cores" 'BEGIN{printf "%.2f", 100*s/n/c}')
echo "=== Jupiter Rust · benchmark $(date '+%F %T') — $NOTA ==="
echo "ventana: ${SECS}s | procesos: ${#PIDS2[@]} | RSS total: $((rss_kb/1024)) MB"
echo "CPU: ${cpu_s} s en ${SECS} s = ${pct} % del total (${cores} hilos; $([ "$SECS" -gt 0 ] && awk -v s="$cpu_s" -v n="$SECS" 'BEGIN{printf "%.2f", s/n}') de un núcleo)"
