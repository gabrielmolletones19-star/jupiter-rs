#!/usr/bin/env bash
# Reproduce la matriz experimental de flags CEF (Linux/Xvfb aislado).
# Uso: scripts/run_matrix.sh [baseline|candidate-a|candidate-b|candidate-c ...]
#      REPS=3 SETTLE=10 MEASURE=10 scripts/run_matrix.sh
# Aplica cada parche temporalmente a src/app.rs, compila release, mide y restaura.
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SCRIPTS_DIR/../../.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"

if [ -z "${CEF_PATH:-}" ]; then
  shopt -s nullglob
  candidates=(
    "$ROOT"/target/release/build/cef-dll-sys/*/out/cef_linux_x86_64
    "$HOME"/Descargas/mi-navegador/jupiter-rs/target/release/build/cef-dll-sys/*/out/cef_linux_x86_64
  )
  for cand in "${candidates[@]}"; do
    if [ -d "$cand" ]; then
      export CEF_PATH="$cand"
      break
    fi
  done
  shopt -u nullglob
fi
if [ -z "${CEF_PATH:-}" ]; then
  echo "Falta CEF_PATH (directorio con archive.json/libcef.so de CEF 158)" >&2
  exit 1
fi

REPS="${REPS:-3}"
SETTLE="${SETTLE:-10}"
MEASURE="${MEASURE:-10}"

if ! git diff --quiet -- src/app.rs; then
  echo "src/app.rs tiene cambios sin guardar; restáuralo antes de ejecutar." >&2
  exit 1
fi

restore_app() {
  git checkout -- src/app.rs
}
trap restore_app EXIT

patches=(
  "baseline|"
  "candidate-a|experiments/cef-flags/patches/01-candidate-a-site-per-process.patch"
  "candidate-b|experiments/cef-flags/patches/02-candidate-b-renderer-process-limit-2.patch"
  "candidate-c|experiments/cef-flags/patches/03-candidate-c-combo-a-b.patch"
)

wanted=("$@")
if [ "${#wanted[@]}" -eq 0 ]; then
  wanted=(baseline candidate-a candidate-b candidate-c)
fi

run_one() {
  local name="$1" patch="$2"
  if [ -n "$patch" ]; then
    git apply "$patch"
  fi
  echo "=== $name: cargo build --release ==="
  cargo build --release
  echo "=== $name: benchmark ($REPS reps, settle ${SETTLE}s, measure ${MEASURE}s) ==="
  python3 "$SCRIPTS_DIR/benchmark.py" \
    --candidate "$name" --reps "$REPS" --settle "$SETTLE" --measure "$MEASURE"
  echo "=== $name: regresión ==="
  python3 "$SCRIPTS_DIR/regression.py" --candidate "$name"
  git checkout -- src/app.rs
}

for entry in "${patches[@]}"; do
  name="${entry%%|*}"
  patch="${entry#*|}"
  for want in "${wanted[@]}"; do
    if [ "$want" = "$name" ]; then
      run_one "$name" "$patch"
    fi
  done
done

echo "Matriz completada. src/app.rs restaurado a master."
