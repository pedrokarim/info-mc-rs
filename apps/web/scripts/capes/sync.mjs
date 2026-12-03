// Met à jour le catalogue des capes à partir d'un relevé NameMC (sortie de scrape-namemc.js).
//
//   node scripts/capes/sync.mjs <relevé.json>           rapport seul, rien n'est écrit
//   node scripts/capes/sync.mjs <relevé.json> --write   écrit textures, compteurs et fiches à remplir
//   node scripts/capes/sync.mjs --check                 vérifie que chaque fiche est complète
//
// Une cape nouvelle reçoit une fiche dont la date, la catégorie et les descriptions sont vides :
// la commande /update-capes les remplit depuis le Minecraft Wiki, puis relance --check.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { decodePng, countPixelDifferences } from './png.mjs';

const webRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const catalogPath = path.join(webRoot, 'src/lib/data/capes.json');
const texturesDir = path.join(webRoot, 'static/images/skins/capes');
const rendersDir = path.join(texturesDir, '3d');

export const CATEGORIES = ['event', 'ownership', 'staff', 'community', 'personal'];
const DATE = /^\d{4}(-\d{2}(-\d{2})?)?$/;

const slugify = (name) =>
  name
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/['’]s\b/g, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

function readCatalog() {
  return JSON.parse(fs.readFileSync(catalogPath, 'utf8'));
}

function writeCatalog(catalog) {
  fs.writeFileSync(catalogPath, JSON.stringify(catalog, null, 2) + '\n');
}

/** Liste les défauts du catalogue : champ vide, date mal formée, fichier absent, doublon. */
function findProblems(catalog) {
  const problems = [];
  const seen = new Map();
  for (const cape of catalog.capes) {
    const label = cape.name || cape.id;
    for (const key of ['id', 'name', 'namemcId', 'file', 'description', 'descriptionLong']) {
      if (!cape[key]) problems.push(`${label} : champ « ${key} » vide`);
    }
    if (!DATE.test(cape.releasedAt ?? '')) problems.push(`${label} : date de sortie absente ou mal formée (AAAA, AAAA-MM ou AAAA-MM-JJ)`);
    if (!CATEGORIES.includes(cape.category)) problems.push(`${label} : catégorie « ${cape.category} » inconnue (${CATEGORIES.join(', ')})`);
    if (!Number.isInteger(cape.users)) problems.push(`${label} : nombre de joueurs absent`);
    if (cape.file && !fs.existsSync(path.join(texturesDir, cape.file))) problems.push(`${label} : texture ${cape.file} introuvable`);
    if (!fs.existsSync(path.join(rendersDir, `${cape.id}.webp`))) problems.push(`${label} : rendu 3D 3d/${cape.id}.webp introuvable (scripts/capes/render-3d.mjs)`);
    for (const key of ['id', 'namemcId', 'file']) {
      const value = `${key}:${cape[key]}`;
      if (seen.has(value)) problems.push(`${label} : ${key} déjà pris par ${seen.get(value)}`);
      seen.set(value, label);
    }
  }
  return problems;
}

function check() {
  const problems = findProblems(readCatalog());
  if (problems.length) {
    console.error(`${problems.length} défaut(s) dans ${path.relative(webRoot, catalogPath)} :`);
    for (const p of problems) console.error(`  - ${p}`);
    process.exit(1);
  }
  console.log('Catalogue complet.');
}

function sync(scrapePath, write) {
  const scrape = JSON.parse(fs.readFileSync(scrapePath, 'utf8'));
  if (!Array.isArray(scrape.capes) || scrape.capes.length === 0) throw new Error('relevé vide');

  const catalog = readCatalog();
  const byNamemcId = new Map(catalog.capes.map((c) => [c.namemcId, c]));
  const added = [], changedTextures = [], countChanges = [];

  for (const remote of scrape.capes) {
    if (!remote.texture) {
      console.warn(`! ${remote.name} : texture non reçue, cape ignorée`);
      continue;
    }
    const png = Buffer.from(remote.texture, 'base64');
    const image = decodePng(png);
    if (image.width !== 64 || image.height !== 32) console.warn(`! ${remote.name} : texture ${image.width}×${image.height}`);

    const local = byNamemcId.get(remote.namemcId);
    if (!local) {
      const id = slugify(remote.name);
      const cape = {
        id, name: remote.name, namemcId: remote.namemcId, file: `${id}.png`,
        releasedAt: null, category: null, users: remote.users, description: '', descriptionLong: '',
      };
      added.push(cape);
      if (write) {
        fs.writeFileSync(path.join(texturesDir, cape.file), png);
        catalog.capes.push(cape);
      }
      continue;
    }

    if (local.users !== remote.users) countChanges.push(`${local.name} : ${local.users} → ${remote.users}`);
    if (write) local.users = remote.users;

    const file = path.join(texturesDir, local.file);
    const differences = fs.existsSync(file) ? countPixelDifferences(decodePng(fs.readFileSync(file)), image) : null;
    if (differences !== 0) {
      changedTextures.push(`${local.name} (${differences === null ? 'absente ou de taille différente' : `${differences} pixels`})`);
      if (write) fs.writeFileSync(file, png);
    }
  }

  const remoteIds = new Set(scrape.capes.map((c) => c.namemcId));
  const gone = catalog.capes.filter((c) => !remoteIds.has(c.namemcId));

  if (write) {
    catalog.syncedAt = scrape.fetchedAt.slice(0, 10);
    writeCatalog(catalog);
  }

  console.log(`NameMC : ${scrape.capes.length} capes ; catalogue : ${catalog.capes.length - (write ? added.length : 0)} avant synchronisation.`);
  console.log(`Nouvelles (${added.length}) :${added.length ? '' : ' aucune'}`);
  for (const c of added) console.log(`  + ${c.name} [${c.namemcId}] → ${c.file}`);
  console.log(`Textures différentes de NameMC (${changedTextures.length}) :${changedTextures.length ? '' : ' aucune'}`);
  for (const t of changedTextures) console.log(`  ~ ${t}`);
  console.log(`Compteurs de joueurs modifiés : ${countChanges.length}`);
  if (gone.length) {
    console.log(`Absentes de NameMC (${gone.length}), à vérifier à la main :`);
    for (const c of gone) console.log(`  ? ${c.name} [${c.namemcId}]`);
  }
  console.log(write ? 'Écrit.' : 'Rien n’est écrit sans --write.');
  if (write && added.length) {
    console.log('Fiches à compléter (releasedAt, category, description, descriptionLong) : ' + added.map((c) => c.id).join(', '));
  }
}

const args = process.argv.slice(2);
if (args[0] === '--check') check();
else if (args[0]) sync(args[0], args.includes('--write'));
else {
  console.error('Usage : node scripts/capes/sync.mjs <relevé.json> [--write] | --check');
  process.exit(2);
}
