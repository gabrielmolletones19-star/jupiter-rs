#!/usr/bin/env bash
# Verificación local (Linux): tests + clippy + diff + enlaces de docs + conteo de tests.
# Equivalente Windows: scripts\build.cmd test --release --locked + build --release --locked
# y clippy en un entorno con el componente instalado.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  export PATH="$HOME/.cargo/bin:$HOME/.local/share/mamba/envs/rust-build/bin:$PATH"
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo no encontrado en PATH" >&2
  exit 1
fi

echo "== 1/5 git diff --check =="
git diff --check
git diff --cached --check

echo "== 2/5 Enlaces internos de la documentación =="
python3 scripts/check_docs_links.py

echo "== 3/5 Tests (--release --locked) =="
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
cargo test --release --locked 2>&1 | tee "$log"
if grep -q '^test result: FAILED' "$log"; then
  echo "Tests fallidos" >&2
  exit 1
fi
total="$(awk '/^test result: ok\./ { sum += $4 } END { print sum + 0 }' "$log")"
echo "Tests OK: $total"

echo "== 4/5 Conteo de tests en docs/ESTADO.md =="
doc_count="$(grep -oE '\*\*Tests\*\*: \*\*[0-9]+\*\*' docs/ESTADO.md | grep -oE '[0-9]+' || true)"
if [ -z "$doc_count" ]; then
  echo "No se encontró '**Tests**: **N**' en docs/ESTADO.md" >&2
  exit 1
fi
if [ "$doc_count" != "$total" ]; then
  echo "docs/ESTADO.md dice $doc_count tests y se ejecutaron $total; actualiza docs/ESTADO.md." >&2
  exit 1
fi
echo "Conteo OK: $doc_count"

echo "== 5/5 Clippy (-D warnings) =="
cargo clippy --release --locked --all-targets -- -D warnings

echo "TODO OK"
