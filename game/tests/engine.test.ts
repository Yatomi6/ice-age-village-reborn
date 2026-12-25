import { describe, expect, it } from 'vitest';
import { GameEngine, createInitialState, migrateSave, SAVE_VERSION } from '../src/core/engine';
import { loadTestContent } from './helpers';

const content = loadTestContent();

function makeEngine(start = 1_000_000) {
  let now = start;
  const engine = new GameEngine(createInitialState(now, content), content, () => now);
  return {
    engine,
    advance: (ms: number) => {
      now += ms;
      engine.tick(now);
    },
    now: () => now,
  };
}

describe('habitats', () => {
  it('places the free ice cave and refuses overlaps', () => {
    const { engine } = makeEngine();
    const h = engine.placeHabitat('ice_cave', 2, 2);
    expect(h).not.toBeNull();
    expect(engine.state.habitats).toHaveLength(1);
    // overlapping placement is rejected
    engine.state.coins = 10_000;
    engine.state.level = 2;
    expect(engine.placeHabitat('snow_field', 3, 3)).toBeNull();
    // free spot works
    expect(engine.placeHabitat('snow_field', 6, 2)).not.toBeNull();
  });

  it('enforces level unlock and costs', () => {
    const { engine } = makeEngine();
    engine.state.coins = 10_000;
    expect(engine.canPlaceHabitat('savanna_plain', 0, 0).ok).toBe(false);
    engine.state.level = 6;
    expect(engine.canPlaceHabitat('savanna_plain', 0, 0).ok).toBe(true);
    const before = engine.state.coins;
    engine.placeHabitat('savanna_plain', 0, 0);
    expect(engine.state.coins).toBe(before - 1600);
  });
});

describe('animals & income', () => {
  it('adopts compatible species and collects accumulated coins', () => {
    const { engine, advance } = makeEngine();
    const h = engine.placeHabitat('ice_cave', 0, 0)!;
    expect(engine.adoptAnimal(h.uid, 'mammoth')).not.toBeNull();
    // incompatible biome / locked species
    expect(engine.canAdopt(h.uid, 'trex').ok).toBe(false);
    advance(10 * 60 * 1000); // 10 minutes
    const pending = engine.pendingCoins(h);
    // base 1 + mammoth 1.2 => 22 coins over 10 min
    expect(pending).toBe(22);
    const coinsBefore = engine.state.coins;
    expect(engine.collect(h.uid)).toBe(22);
    expect(engine.state.coins).toBe(coinsBefore + 22);
    expect(engine.pendingCoins(h)).toBe(0);
  });

  it('caps stored income to habitat capacity hours', () => {
    const { engine, advance } = makeEngine();
    const h = engine.placeHabitat('ice_cave', 0, 0)!;
    engine.adoptAnimal(h.uid, 'mammoth');
    advance(30 * 3600 * 1000); // 30h, cap is 8h
    // (1 + 1.2) * 480 = 1056
    expect(engine.pendingCoins(h)).toBe(1056);
  });
});

describe('breeding', () => {
  it('produces a baby after breed time', () => {
    const { engine, advance } = makeEngine();
    engine.state.coins = 1000;
    engine.state.level = 2;
    const h = engine.placeHabitat('snow_field', 0, 0)!;
    engine.adoptAnimal(h.uid, 'mammoth');
    engine.adoptAnimal(h.uid, 'mammoth');
    const job = engine.startBreeding(h.uid, 'mammoth');
    expect(job).not.toBeNull();
    advance(30 * 1000);
    expect(h.animals).toHaveLength(3);
    expect(engine.state.stats.animalsBred).toBe(1);
  });

  it('can be accelerated with acorns', () => {
    const { engine } = makeEngine();
    engine.state.coins = 1000;
    engine.state.level = 2;
    const h = engine.placeHabitat('snow_field', 0, 0)!;
    engine.adoptAnimal(h.uid, 'mammoth');
    engine.adoptAnimal(h.uid, 'mammoth');
    const job = engine.startBreeding(h.uid, 'mammoth')!;
    engine.state.acorns = 10;
    expect(engine.accelerateBreeding(job.id)).toBe(true);
    expect(h.animals).toHaveLength(3);
  });
});

describe('quests & progression', () => {
  it('completes the welcome quest and unlocks the next', () => {
    const { engine } = makeEngine();
    const ids = engine.state.quests.active;
    expect(ids).toContain('q_welcome');
    const h = engine.placeHabitat('ice_cave', 0, 0)!;
    engine.adoptAnimal(h.uid, 'mammoth');
    expect(engine.questView('q_welcome')!.ready).toBe(true);
    const coins = engine.state.coins;
    expect(engine.claimQuest('q_welcome')).toBe(true);
    expect(engine.state.coins).toBe(coins + 120);
    expect(engine.state.quests.completed).toContain('q_welcome');
    expect(engine.state.quests.active).not.toContain('q_welcome');
  });

  it('levels up and unlocks species', () => {
    const { engine } = makeEngine();
    expect(engine.speciesUnlocked('sabertooth')).toBe(false);
    engine.addXp(5000);
    expect(engine.state.level).toBeGreaterThan(4);
    expect(engine.speciesUnlocked('sabertooth')).toBe(true);
  });
});


describe('saves', () => {
  it('migrates v1 saves to the current version', () => {
    const now = 1_000_000;
    const old = { ...createInitialState(now, content), version: 1 } as Record<string, unknown>;
    const migrated = migrateSave(old);
    expect(migrated).not.toBeNull();
    expect(migrated!.version).toBe(SAVE_VERSION);
  });
  it('rejects unknown versions', () => {
    expect(migrateSave({ version: 999 })).toBeNull();
  });
});
