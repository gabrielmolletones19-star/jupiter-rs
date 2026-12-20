# Parches de flags CEF (carril 4)

Base: `master` `4bdd448`. `src/app.rs` queda **idéntico a master** al terminar el
experimento; estos parches son los diffs aplicados temporalmente para compilar y medir
cada candidato.

| Fichero | Candidato | Cambio real en `src/app.rs` | Flags efectivos |
|---|---|---|---|
| — | `baseline` | sin cambios (master) | `--disable-features` actual (`SpareRendererForSitePerProcess`, `AudioServiceOutOfProcess`, …) + flags Linux existentes |
| `01-candidate-a-site-per-process.patch` | `candidate-a` | `add_disabled_feature(cmd, "SitePerProcess");` | añade `SitePerProcess` a `--disable-features` (`--disable-features=…,SitePerProcess`) |
| `02-candidate-b-renderer-process-limit-2.patch` | `candidate-b` | `append_switch_value_if_missing(cmd, "renderer-process-limit", "2");` + helper | `--renderer-process-limit=2` (switch con valor separado por `=`) |
| `03-candidate-c-combo-a-b.patch` | `candidate-c` | ambos cambios anteriores | `--disable-features=…,SitePerProcess` y `--renderer-process-limit=2` |

Aplicar/restaurar manualmente:

```bash
git apply experiments/cef-flags/patches/01-candidate-a-site-per-process.patch
cargo build --release
# ... medir ...
git checkout -- src/app.rs
```

`scripts/run_matrix.sh` aplica cada parche en orden, compila, mide, ejecuta la regresión
y restaura `src/app.rs` siempre (también con `trap` si falla).
