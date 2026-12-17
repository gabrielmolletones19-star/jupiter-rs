#!/usr/bin/env bash
# Compila jupiter-rs en Linux/macOS.
# Requisitos: Rust (rustup), cmake, ninja, gcc/clang con C++ y ~1 GB libre para la
# descarga de CEF que hace cef-dll-sys la primera vez.
# Uso: scripts/build.sh build --release   (o check, clean, run...)
set -euo pipefail
cd "$(dirname "$0")/.."
cargo "$@"
