## Qué hace y por qué

<!-- Describe el cambio y el motivo. Si cierra un issue, enlázalo. -->

## Cómo se probó

- [ ] `scripts\build.cmd test --release --locked` (Windows) o `bash scripts/build.sh test --release --locked` (Linux)
- [ ] `build --release --locked` sin warnings nuevos
- [ ] Prueba manual / smoke indicando SO y pasos (si toca UI)
- [ ] `git diff --check` limpio

## Checklist

- [ ] Cambio pequeño y enfocado (sin mezclar refactor grande con feature).
- [ ] Sin binarios, tokens, contraseñas ni datos personales en el diff.
- [ ] Actualicé `README.md` y `docs/` si cambia el comportamiento o el plan.
- [ ] Si toca rendimiento, anoté medición antes/después en `docs/BENCHMARK.md`.
- [ ] Acepto publicar mi contribución bajo la Jupiter Rust Attribution License 1.0 (`LICENSE`).
