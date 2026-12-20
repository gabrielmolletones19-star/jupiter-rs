#!/usr/bin/env python3
"""Lanza el smoke de S0 contra el binario del build limpio.

Reutiliza literalmente `s0/scripts/smoke.py` (sin duplicarlo ni tocar s0/),
cambiando solo las rutas globales ROOT/BIN/PAGES/MEASURE/DEFAULT_OUT.
Variables opcionales:
- CLEAN_BUILD_BIN: binario a probar (por defecto ../target/release/servo-s0-shell)
- CLEAN_BUILD_OUT: directorio de salida (por defecto ../results)
"""
import importlib.util
import os
import sys
from pathlib import Path

sys.dont_write_bytecode = True

CLEAN_DIR = Path(__file__).resolve().parent.parent
S0_DIR = CLEAN_DIR.parent / "s0"

spec = importlib.util.spec_from_file_location("s0_smoke", S0_DIR / "scripts" / "smoke.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

mod.ROOT = S0_DIR
mod.BIN = Path(
    os.environ.get("CLEAN_BUILD_BIN", CLEAN_DIR / "target" / "release" / "servo-s0-shell")
)
mod.PAGES = S0_DIR / "pages"
mod.MEASURE = S0_DIR / "scripts" / "measure.py"
mod.DEFAULT_OUT = Path(os.environ.get("CLEAN_BUILD_OUT", CLEAN_DIR / "results"))

if __name__ == "__main__":
    sys.exit(mod.main())
