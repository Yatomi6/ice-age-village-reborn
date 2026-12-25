import type { Biome, HabitatDef, QuestDef, SpeciesDef } from './types';

export interface ProgressionDef {
  maxLevel: number;
  xpBase: number;
  xpExponent: number;
  startCoins: number;
  startAcorns: number;
  maxActiveQuests: number;
}

export interface RawContent {
  progression: ProgressionDef;
  biomes: Record<string, { name: string; color: string }>;
  habitats: HabitatDef[];
  animals: SpeciesDef[];
  quests: QuestDef[];
  givers: Record<string, { name: string; color: string }>;
}

export interface ContentDB {
  progression: ProgressionDef;
  biomes: Record<Biome, { name: string; color: string }> | Record<string, { name: string; color: string }>;
  habitats: HabitatDef[];
  habitatById: Record<string, HabitatDef>;
  animals: SpeciesDef[];
  animalById: Record<string, SpeciesDef>;
  animalsByBiome: Record<string, SpeciesDef[]>;
  quests: QuestDef[];
  questById: Record<string, QuestDef>;
  givers: Record<string, { name: string; color: string }>;
}

export const CONTENT_SCHEMA_VERSION = 1;

export interface ContentIndex {
  schemaVersion: number;
  contentVersion: string;
  name: string;
  files: string[];
  mods?: string[];
}

/** Build indexed lookups from raw content files. */
export function buildContent(raw: RawContent): ContentDB {
  const habitatById = Object.fromEntries(raw.habitats.map((h) => [h.id, h]));
  const animalById = Object.fromEntries(raw.animals.map((s) => [s.id, s]));
  const animalsByBiome: Record<string, SpeciesDef[]> = {};
  for (const s of raw.animals) (animalsByBiome[s.biome] ??= []).push(s);
  const questById = Object.fromEntries(raw.quests.map((q) => [q.id, q]));
  return {
    progression: raw.progression,
    biomes: raw.biomes,
    habitats: raw.habitats,
    habitatById,
    animals: raw.animals,
    animalById,
    animalsByBiome,
    quests: raw.quests,
    questById,
    givers: raw.givers,
  };
}

const BIOMES = ['ice', 'forest', 'savanna', 'jungle', 'dino', 'ocean'];
const RARITIES = ['common', 'rare', 'epic', 'legendary'];
const SHAPES = ['mammoth', 'cat', 'sloth', 'bird', 'dino', 'reptile', 'rodent', 'bear', 'fish'];
const OBJECTIVES = [
  'placeHabitat',
  'collectCoins',
  'breedAnimal',
  'reachLevel',
  'placeAnimal',
  'spendCoins',
];

/** Validate raw content; returns a list of human-readable errors. */
export function validateRawContent(raw: RawContent): string[] {
  const errors: string[] = [];
  const isNum = (v: unknown) => typeof v === 'number' && Number.isFinite(v);
  const isStr = (v: unknown) => typeof v === 'string' && v.length > 0;

  if (!raw.progression || !isNum(raw.progression.maxLevel) || !isNum(raw.progression.xpBase)) {
    errors.push('progression: champs numériques manquants');
  }
  const ids = new Set<string>();
  for (const h of raw.habitats ?? []) {
    const tag = `habitat:${h.id}`;
    if (!isStr(h.id)) errors.push('habitat sans id');
    if (ids.has(tag)) errors.push(`id dupliqué ${tag}`);
    ids.add(tag);
    if (!BIOMES.includes(h.biome)) errors.push(`${tag}: biome inconnu ${h.biome}`);
    if (!isNum(h.w) || !isNum(h.h) || h.w <= 0 || h.h <= 0) errors.push(`${tag}: dimensions invalides`);
    if (!isNum(h.capacity) || h.capacity <= 0) errors.push(`${tag}: capacité invalide`);
    if (!isNum(h.unlockLevel)) errors.push(`${tag}: unlockLevel invalide`);
  }
  if (!raw.biomes || Object.keys(raw.biomes).length === 0) errors.push('biomes manquants');

  const animalIds = new Set<string>();
  for (const a of raw.animals ?? []) {
    const tag = `animal:${a.id}`;
    if (!isStr(a.id)) errors.push('animal sans id');
    if (animalIds.has(a.id)) errors.push(`id dupliqué ${tag}`);
    animalIds.add(a.id);
    if (!BIOMES.includes(a.biome)) errors.push(`${tag}: biome inconnu ${a.biome}`);
    if (!RARITIES.includes(a.rarity)) errors.push(`${tag}: rareté inconnue ${a.rarity}`);
    if (!SHAPES.includes(a.shape)) errors.push(`${tag}: forme inconnue ${a.shape}`);
    if (!isNum(a.incomePerMin) || a.incomePerMin <= 0) errors.push(`${tag}: incomePerMin invalide`);
    if (!isNum(a.breedTimeSec) || a.breedTimeSec < 0) errors.push(`${tag}: breedTimeSec invalide`);
    if (!isNum(a.unlockLevel)) errors.push(`${tag}: unlockLevel invalide`);
  }

  const questIds = new Set<string>();
  for (const q of raw.quests ?? []) {
    const tag = `quest:${q.id}`;
    if (!isStr(q.id)) errors.push('quête sans id');
    if (questIds.has(q.id)) errors.push(`id dupliqué ${tag}`);
    questIds.add(q.id);
    if (!isNum(q.unlockLevel)) errors.push(`${tag}: unlockLevel invalide`);
    if (!Array.isArray(q.objectives) || q.objectives.length === 0)
      errors.push(`${tag}: objectifs manquants`);
    for (const o of q.objectives ?? []) {
      if (!OBJECTIVES.includes(o.type)) errors.push(`${tag}: type d'objectif inconnu ${o.type}`);
      if (!isNum(o.count) || o.count <= 0) errors.push(`${tag}: count invalide`);
    }
    if (!q.rewards || !isNum(q.rewards.xp)) errors.push(`${tag}: récompenses invalides`);
  }
  for (const q of raw.quests ?? []) {
    if (q.requires && !questIds.has(q.requires))
      errors.push(`quest:${q.id}: requires inconnu ${q.requires}`);
  }
  return errors;
}

/** Fetch the base content (and optional mods) at runtime. */
export async function loadContentFromUrl(baseUrl = '/'): Promise<ContentDB> {
  const indexRes = await fetch(new URL('index.json', new URL(baseUrl, location.href)));
  if (!indexRes.ok) throw new Error(`Content index introuvable (${indexRes.status})`);
  const index = (await indexRes.json()) as ContentIndex;
  if (index.schemaVersion !== CONTENT_SCHEMA_VERSION) {
    throw new Error(`Schéma de contenu non supporté : ${index.schemaVersion}`);
  }
  const raw = await loadRawPack(baseUrl, index.files);
  await mergeMods(raw, baseUrl, index.mods ?? []);
  const errors = validateRawContent(raw);
  if (errors.length > 0) throw new Error(`Contenu invalide :\n${errors.join('\n')}`);
  return buildContent(raw);
}

async function loadRawPack(baseUrl: string, files: string[]): Promise<RawContent> {
  const raw: RawContent = {
    progression: { maxLevel: 50, xpBase: 40, xpExponent: 1.45, startCoins: 200, startAcorns: 3, maxActiveQuests: 3 },
    biomes: {},
    habitats: [],
    animals: [],
    quests: [],
    givers: {},
  };
  for (const file of files) {
    const res = await fetch(new URL(file, new URL(baseUrl, location.href)));
    if (!res.ok) throw new Error(`Impossible de charger ${file} (${res.status})`);
    const data = await res.json();
    if (data.progression) Object.assign(raw.progression, data.progression);
    if (data.biomes) Object.assign(raw.biomes, data.biomes);
    if (data.habitats) raw.habitats.push(...data.habitats);
    if (data.animals) raw.animals.push(...data.animals);
    if (data.givers) Object.assign(raw.givers, data.givers);
    if (data.quests) raw.quests.push(...data.quests);
  }
  return raw;
}

/** Each mod is a JSON document shaped like a partial RawContent. */
async function mergeMods(raw: RawContent, baseUrl: string, modFiles: string[]): Promise<void> {
  for (const file of modFiles) {
    try {
      const res = await fetch(new URL(file, new URL(baseUrl, location.href)));
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const extra = (await res.json()) as Partial<RawContent>;
      raw.habitats.push(...(extra.habitats ?? []));
      raw.animals.push(...(extra.animals ?? []));
      raw.quests.push(...(extra.quests ?? []));
      Object.assign(raw.givers, extra.givers ?? {});
      Object.assign(raw.biomes, extra.biomes ?? {});
      console.info(`[content] mod chargé : ${file}`);
    } catch (err) {
      console.warn(`[content] mod ignoré : ${file}`, err);
    }
  }
}
