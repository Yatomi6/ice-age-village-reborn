import { describe, expect, it } from 'vitest';
import { loadTestContent } from './helpers';

describe('content validation', () => {
  const content = loadTestContent();

  it('has unique ids and valid references', () => {
    const ids = [...content.habitats.map((h) => h.id), ...content.animals.map((a) => a.id)];
    expect(new Set(ids).size).toBe(ids.length);
    for (const a of content.animals) expect(content.biomes[a.biome]).toBeTruthy();
    for (const q of content.quests) {
      if (q.requires) expect(content.questById[q.requires]).toBeTruthy();
    }
  });

  it('has content for every biome used by habitats', () => {
    for (const h of content.habitats) {
      expect((content.animalsByBiome[h.biome] ?? []).length).toBeGreaterThan(0);
    }
  });
});
