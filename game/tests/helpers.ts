import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildContent, validateRawContent, type ContentDB, type RawContent } from '../src/core/content';

/** Load base content JSON files from the repository `content/` folder for tests. */
export function loadTestContent(): ContentDB {
  const dir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../content');
  const index = JSON.parse(fs.readFileSync(path.join(dir, 'index.json'), 'utf8')) as { files: string[] };
  const raw: RawContent = {
    progression: { maxLevel: 50, xpBase: 40, xpExponent: 1.45, startCoins: 200, startAcorns: 3, maxActiveQuests: 3 },
    biomes: {},
    habitats: [],
    animals: [],
    quests: [],
    givers: {},
  };
  for (const file of index.files) {
    const data = JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8'));
    if (data.progression) Object.assign(raw.progression, data.progression);
    if (data.biomes) Object.assign(raw.biomes, data.biomes);
    if (data.habitats) raw.habitats.push(...data.habitats);
    if (data.animals) raw.animals.push(...data.animals);
    if (data.givers) Object.assign(raw.givers, data.givers);
    if (data.quests) raw.quests.push(...data.quests);
  }
  const errors = validateRawContent(raw);
  if (errors.length > 0) throw new Error(`Contenu invalide:\n${errors.join('\n')}`);
  return buildContent(raw);
}
