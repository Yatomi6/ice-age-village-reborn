/** Shared domain types for Ice Age Village: Reborn. */

export type Biome = 'ice' | 'forest' | 'savanna' | 'jungle' | 'dino' | 'ocean';
export type Rarity = 'common' | 'rare' | 'epic' | 'legendary';
export type CreatureShape =
  | 'mammoth'
  | 'cat'
  | 'sloth'
  | 'bird'
  | 'dino'
  | 'reptile'
  | 'rodent'
  | 'bear'
  | 'fish';

export interface Cost {
  coins?: number;
  acorns?: number;
}

export interface HabitatDef {
  id: string;
  name: string;
  biome: Biome;
  /** Footprint in tiles. */
  w: number;
  h: number;
  desc: string;
  cost: Cost;
  unlockLevel: number;
  /** Max animals living in the habitat. */
  capacity: number;
  /** Income bonus on top of animal base production (coins/min). */
  baseIncomePerMin: number;
  /** Stored income is capped to this many hours. */
  capHours: number;
  palette: { ground: string; accent: string; rim: string; detail: string };
}

export interface SpeciesDef {
  id: string;
  name: string;
  biome: Biome;
  rarity: Rarity;
  shape: CreatureShape;
  /** Coins per minute produced by one animal. */
  incomePerMin: number;
  /** Time to breed one baby, in seconds. */
  breedTimeSec: number;
  unlockLevel: number;
  /** Default name pool / flavour. */
  desc: string;
  palette: { body: string; belly: string; accent: string };
  size: number;
}

export type ObjectiveType =
  | 'placeHabitat'
  | 'collectCoins'
  | 'breedAnimal'
  | 'reachLevel'
  | 'placeAnimal'
  | 'spendCoins';

export interface ObjectiveDef {
  type: ObjectiveType;
  /** Optional filter, e.g. biome id or habitat def id. */
  target?: string;
  count: number;
  label: string;
}

export interface QuestDef {
  id: string;
  giver: string;
  giverColor: string;
  title: string;
  text: string;
  unlockLevel: number;
  requires?: string;
  objectives: ObjectiveDef[];
  rewards: { coins?: number; acorns?: number; xp: number };
}

export interface AnimalInstance {
  uid: string;
  speciesId: string;
  name?: string;
  bornAt: number;
  lastCollectedAt: number;
}

export interface PlacedHabitat {
  uid: string;
  defId: string;
  x: number;
  y: number;
  animals: AnimalInstance[];
  placedAt: number;
  lastCollectedAt: number;
}

export interface BreedingJob {
  id: string;
  habitatUid: string;
  speciesId: string;
  startedAt: number;
  endsAt: number;
  accelerated: boolean;
}

export interface QuestProgress {
  active: string[];
  completed: string[];
}

export interface GameState {
  version: number;
  createdAt: number;
  lastTick: number;
  playerName: string;
  coins: number;
  acorns: number;
  xp: number;
  level: number;
  habitats: PlacedHabitat[];
  breeding: BreedingJob[];
  unlockedSpecies: Record<string, true>;
  quests: QuestProgress;
  stats: {
    coinsCollected: number;
    coinsSpent: number;
    animalsBred: number;
    habitatsPlaced: number;
  };
  nextUid: number;
}

export type GameEvent =
  | { type: 'habitatPlaced'; biome: Biome; defId: string }
  | { type: 'animalPlaced'; speciesId: string; biome: Biome }
  | { type: 'coinsCollected'; amount: number }
  | { type: 'coinsSpent'; amount: number }
  | { type: 'animalBred'; speciesId: string }
  | { type: 'levelUp'; level: number };
