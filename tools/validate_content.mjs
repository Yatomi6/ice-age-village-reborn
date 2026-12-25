#!/usr/bin/env node
/**
 * Validate the repository `content/` folder (base pack + mods).
 * Usage: node tools/validate_content.mjs [contentDir]
 */
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

const dir = path.resolve(process.argv[2] ?? 'content');
const errors = [];
const read = (file) => JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8'));

let index;
try {
  index = read('index.json');
} catch (err) {
  console.error(`index.json illisible: ${err.message}`);
  process.exit(1);
}
if (index.schemaVersion !== 1) errors.push(`schemaVersion non supporté: ${index.schemaVersion}`);

const raw = { progression: {}, biomes: {}, habitats: [], animals: [], quests: [], givers: {} };
for (const file of index.files ?? []) {
  let data;
  try {
    data = read(file);
  } catch (err) {
    errors.push(`${file}: ${err.message}`);
    continue;
  }
  if (data.progression) Object.assign(raw.progression, data.progression);
  if (data.biomes) Object.assign(raw.biomes, data.biomes);
  if (data.givers) Object.assign(raw.givers, data.givers);
  if (data.habitats) raw.habitats.push(...data.habitats);
  if (data.animals) raw.animals.push(...data.animals);
  if (data.quests) raw.quests.push(...data.quests);
}

const BIOMES = ['ice', 'forest', 'savanna', 'jungle', 'dino', 'ocean'];
const seen = new Set();
for (const h of raw.habitats) {
  if (seen.has(`h:${h.id}`)) errors.push(`habitat dupliqué: ${h.id}`);
  seen.add(`h:${h.id}`);
  if (!BIOMES.includes(h.biome)) errors.push(`habitat ${h.id}: biome inconnu ${h.biome}`);
  if (!raw.biomes[h.biome]) errors.push(`habitat ${h.id}: biome non défini ${h.biome}`);
}
for (const a of raw.animals) {
  if (seen.has(`a:${a.id}`)) errors.push(`animal dupliqué: ${a.id}`);
  seen.add(`a:${a.id}`);
  if (!BIOMES.includes(a.biome)) errors.push(`animal ${a.id}: biome inconnu ${a.biome}`);
  if (!(a.incomePerMin > 0)) errors.push(`animal ${a.id}: incomePerMin invalide`);
  if (!(a.breedTimeSec >= 0)) errors.push(`animal ${a.id}: breedTimeSec invalide`);
}
const questIds = new Set(raw.quests.map((q) => q.id));
if (questIds.size !== raw.quests.length) errors.push('identifiants de quête dupliqués');
for (const q of raw.quests) {
  if (!q.objectives?.length) errors.push(`quête ${q.id}: aucun objectif`);
  if (q.requires && !questIds.has(q.requires)) errors.push(`quête ${q.id}: requires inconnu ${q.requires}`);
}

if (errors.length) {
  console.error(`Contenu invalide (${errors.length} erreur(s)):`);
  for (const e of errors) console.error(` - ${e}`);
  process.exit(1);
}
console.log(
  `Contenu valide: ${raw.habitats.length} habitats, ${raw.animals.length} animaux, ${raw.quests.length} quêtes.`,
);
