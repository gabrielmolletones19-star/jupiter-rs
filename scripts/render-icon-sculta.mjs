// Renderiza assets/icon.sculta a assets/icon-source.png (512 px, fondo transparente,
// sin etiquetas) usando el motor Sculta (WASM). Herramienta opcional de diseño:
//   npm install --no-save sculta-3d
//   node scripts/render-icon-sculta.mjs
// Después, para regenerar el .ico/.png incrustados en el ejecutable:
//   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\make-icon.ps1
import { loadSculta } from 'sculta-3d';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';

const src = fileURLToPath(new URL('../assets/icon.sculta', import.meta.url));
const out = fileURLToPath(new URL('../assets/icon-source.png', import.meta.url));
const code = fs.readFileSync(src, 'utf8');
const engine = await loadSculta();
const session = engine.createSession();
const obs = session.eval(code, { strict: true });
if (!obs.ok) {
  console.error(obs.text);
  process.exit(1);
}
const png = session.exportViewPngBytes({
  view: 'iso',
  size: 512,
  scene: true,
  transparent: true,
  labels: false,
});
fs.writeFileSync(out, png);
session.free();
console.log(`icono renderizado: ${out} (${png.length} B)`);
