// Rendus 3D figés des capes (static/images/skins/capes/3d/<id>.webp), calculés une fois par le
// moteur Rust du dépôt (crates/mc-render3d) : la galerie affiche des images, sans WebGL.
//
//   node scripts/capes/render-3d.mjs          rend les capes qui n'ont pas encore d'image
//   node scripts/capes/render-3d.mjs --all    refait toutes les images (après un changement de réglage)
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const webRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const repoRoot = path.resolve(webRoot, '../..');
const texturesDir = path.join(webRoot, 'static/images/skins/capes');
const rendersDir = path.join(texturesDir, '3d');
const skin = path.join(webRoot, 'static/images/skins/PedroKarim64.png');
const binary = path.join(repoRoot, 'target/release/examples', process.platform === 'win32' ? 'cape_renders.exe' : 'cape_renders');

// Réglages du rendu : image 300 × 400 (affichée en 150 × 200 dans les cartes, nette sur écran
// haute densité), vue de dos à 210° et 15° de plongée, scène rendue 4 fois plus grande puis
// réduite en lumière linéaire pour effacer les bords en escalier.
const RENDER = { width: 300, height: 400, theta: 210, phi: 15, supersample: 4, linear: 1 };

const catalog = JSON.parse(fs.readFileSync(path.join(webRoot, 'src/lib/data/capes.json'), 'utf8'));
const all = process.argv.includes('--all');
fs.mkdirSync(rendersDir, { recursive: true });

const todo = catalog.capes.filter((cape) => all || !fs.existsSync(path.join(rendersDir, `${cape.id}.webp`)));
if (todo.length === 0) {
  console.log('Tous les rendus 3D existent déjà (--all pour les refaire).');
  process.exit(0);
}

const build = spawnSync('cargo', ['build', '--release', '-p', 'mc-render3d', '--example', 'cape_renders'], {
  cwd: repoRoot,
  stdio: 'inherit',
});
if (build.status !== 0) process.exit(build.status ?? 1);

const pairs = todo.map((cape) => `${path.join(texturesDir, cape.file)}=${path.join(rendersDir, `${cape.id}.webp`)}`);
const run = spawnSync(
  binary,
  [skin, RENDER.width, RENDER.height, RENDER.theta, RENDER.phi, RENDER.supersample, RENDER.linear, ...pairs].map(String),
  { stdio: ['ignore', 'pipe', 'inherit'], encoding: 'utf8' },
);
if (run.status !== 0) process.exit(run.status ?? 1);
console.log(`${todo.length} rendu(s) 3D écrit(s) dans ${path.relative(webRoot, rendersDir)}.`);
