import type { ContentDB } from './content';
import { levelFromXp, xpForLevel } from './data/levels';
import { Emitter } from './emitter';
import { clamp, uid } from './rng';
import type {
  AnimalInstance,
  Biome,
  BreedingJob,
  GameState,
  HabitatDef,
  PlacedHabitat,
  QuestDef,
  SpeciesDef,
} from './types';

export const GRID_W = 20;
export const GRID_H = 14;
export const SAVE_KEY = 'iav-reborn-save-v2';
export const SAVE_VERSION = 2;
export const LEGACY_SAVE_KEY = 'iav-reborn-save-v1';

export interface EngineEvents {
  changed: void;
  toast: { text: string; icon?: string; kind?: 'info' | 'good' | 'warn' };
  levelUp: { level: number };
}

export interface QuestObjectiveProgress {
  label: string;
  current: number;
  target: number;
  done: boolean;
}

export interface QuestView {
  def: QuestDef;
  objectives: QuestObjectiveProgress[];
  ready: boolean;
}

export function createInitialState(now: number, content: ContentDB): GameState {
  const p = content.progression;
  return {
    version: SAVE_VERSION,
    createdAt: now,
    lastTick: now,
    playerName: 'Chef du village',
    coins: p.startCoins,
    acorns: p.startAcorns,
    xp: 0,
    level: 1,
    habitats: [],
    breeding: [],
    unlockedSpecies: { mammoth: true },
    quests: { active: [], completed: [] },
    stats: { coinsCollected: 0, coinsSpent: 0, animalsBred: 0, habitatsPlaced: 0 },
    nextUid: 1,
  };
}

type Migration = (state: Record<string, unknown>) => Record<string, unknown>;

/** Automatic save migrations, keyed by the version being upgraded from. */
const MIGRATIONS: Record<number, Migration> = {
  1: (old) => ({ ...old, version: 2 }),
};

export function migrateSave(raw: Record<string, unknown>): GameState | null {
  let state: Record<string, unknown> = raw;
  let version = Number(state.version ?? 0);
  while (version < SAVE_VERSION) {
    const migrate = MIGRATIONS[version];
    if (!migrate) return null;
    state = migrate(state);
    version = Number(state.version ?? version + 1);
  }
  if (version !== SAVE_VERSION) return null;
  // Defensive defaults for fields added over time
  state.stats = { coinsCollected: 0, coinsSpent: 0, animalsBred: 0, habitatsPlaced: 0, ...(state.stats as object) };
  state.breeding ??= [];
  state.quests ??= { active: [], completed: [] };
  return state as unknown as GameState;
}

export class GameEngine {
  readonly events = new Emitter<EngineEvents>();

  constructor(
    public state: GameState,
    public readonly content: ContentDB,
    private nowFn: () => number = Date.now,
  ) {
    this.refreshQuests();
  }

  static load(content: ContentDB, now = Date.now()): GameEngine {
    let state = createInitialState(now, content);
    try {
      const raw =
        localStorage.getItem(SAVE_KEY) ??
        localStorage.getItem(LEGACY_SAVE_KEY);
      if (raw) {
        const migrated = migrateSave(JSON.parse(raw));
        if (migrated) state = migrated;
        else console.warn('[save] version non migrable, nouvelle partie');
      }
    } catch (err) {
      console.warn('[save] sauvegarde illisible, nouvelle partie', err);
    }
    const engine = new GameEngine(state, content, () => Date.now());
    engine.tick(now, true);
    return engine;
  }

  save(): void {
    try {
      localStorage.setItem(SAVE_KEY, JSON.stringify(this.state));
    } catch (err) {
      console.warn('[save] échec de sauvegarde', err);
    }
  }

  private emitChanged(): void {
    this.events.emit('changed', undefined);
  }

  toast(text: string, icon?: string, kind: 'info' | 'good' | 'warn' = 'info'): void {
    this.events.emit('toast', { text, icon, kind });
  }

  // ---------- content shortcuts ----------

  habitatDef(id: string): HabitatDef | undefined {
    return this.content.habitatById[id];
  }

  speciesDef(id: string): SpeciesDef | undefined {
    return this.content.animalById[id];
  }

  xpThreshold(level: number): number {
    return xpForLevel(this.content.progression, level);
  }

  // ---------- economy ----------

  canAfford(cost: { coins?: number; acorns?: number }): boolean {
    const s = this.state;
    return (cost.coins ?? 0) <= s.coins && (cost.acorns ?? 0) <= s.acorns;
  }

  private pay(cost: { coins?: number; acorns?: number }): void {
    const s = this.state;
    const coins = cost.coins ?? 0;
    const acorns = cost.acorns ?? 0;
    s.coins -= coins;
    s.acorns -= acorns;
    s.stats.coinsSpent += coins;
  }

  habitatIncomePerMin(h: PlacedHabitat): number {
    const def = this.habitatDef(h.defId);
    if (!def) return 0;
    return (
      def.baseIncomePerMin +
      h.animals.reduce((sum, a) => sum + (this.speciesDef(a.speciesId)?.incomePerMin ?? 0), 0)
    );
  }

  pendingCoins(h: PlacedHabitat, now = this.nowFn()): number {
    const def = this.habitatDef(h.defId);
    if (!def) return 0;
    const capMs = def.capHours * 3600 * 1000;
    const elapsedBase = clamp(now - h.lastCollectedAt, 0, capMs) / 60000;
    let coins = def.baseIncomePerMin * elapsedBase;
    for (const a of h.animals) {
      const sp = this.speciesDef(a.speciesId);
      if (!sp) continue;
      const elapsed = clamp(now - a.lastCollectedAt, 0, capMs) / 60000;
      coins += sp.incomePerMin * elapsed;
    }
    return Math.floor(coins);
  }

  collect(habitatUid: string, now = this.nowFn()): number {
    const h = this.state.habitats.find((x) => x.uid === habitatUid);
    if (!h) return 0;
    const amount = this.pendingCoins(h, now);
    if (amount <= 0) return 0;
    h.lastCollectedAt = now;
    for (const a of h.animals) a.lastCollectedAt = now;
    this.state.coins += amount;
    this.state.stats.coinsCollected += amount;
    this.addXp(Math.max(1, Math.round(amount / 20)));
    this.toast(`+${amount} pièces`, '🪙', 'good');
    this.refreshQuests();
    this.emitChanged();
    return amount;
  }

  addXp(amount: number): void {
    const s = this.state;
    if (amount <= 0) return;
    s.xp += amount;
    const newLevel = levelFromXp(this.content.progression, s.xp);
    if (newLevel > s.level) {
      s.level = newLevel;
      this.events.emit('levelUp', { level: newLevel });
      this.toast(`Niveau ${newLevel} atteint !`, '⭐', 'good');
      this.refreshQuests();
    }
  }

  // ---------- habitats ----------

  isAreaFree(def: HabitatDef, x: number, y: number): boolean {
    if (x < 0 || y < 0 || x + def.w > GRID_W || y + def.h > GRID_H) return false;
    for (const h of this.state.habitats) {
      const other = this.habitatDef(h.defId);
      if (!other) continue;
      const overlap =
        x < h.x + other.w && x + def.w > h.x && y < h.y + other.h && y + def.h > h.y;
      if (overlap) return false;
    }
    return true;
  }

  canPlaceHabitat(defId: string, x: number, y: number): { ok: boolean; reason?: string } {
    const def = this.habitatDef(defId);
    if (!def) return { ok: false, reason: 'Habitat inconnu' };
    if (def.unlockLevel > this.state.level)
      return { ok: false, reason: `Niveau ${def.unlockLevel} requis` };
    if (!this.canAfford(def.cost)) return { ok: false, reason: 'Ressources insuffisantes' };
    if (!this.isAreaFree(def, x, y)) return { ok: false, reason: 'Emplacement occupé' };
    return { ok: true };
  }

  placeHabitat(defId: string, x: number, y: number, now = this.nowFn()): PlacedHabitat | null {
    const check = this.canPlaceHabitat(defId, x, y);
    if (!check.ok) {
      this.toast(check.reason ?? 'Impossible de construire ici', '⚠️', 'warn');
      return null;
    }
    const def = this.habitatDef(defId)!;
    this.pay(def.cost);
    const habitat: PlacedHabitat = {
      uid: uid(this.state, 'h'),
      defId,
      x,
      y,
      animals: [],
      placedAt: now,
      lastCollectedAt: now,
    };
    this.state.habitats.push(habitat);
    this.state.stats.habitatsPlaced++;
    this.refreshQuests();
    this.emitChanged();
    return habitat;
  }

  // ---------- animals ----------

  speciesUnlocked(speciesId: string): boolean {
    const sp = this.speciesDef(speciesId);
    return !!sp && sp.unlockLevel <= this.state.level;
  }

  canAdopt(habitatUid: string, speciesId: string): { ok: boolean; reason?: string } {
    const h = this.state.habitats.find((x) => x.uid === habitatUid);
    const sp = this.speciesDef(speciesId);
    const def = h ? this.habitatDef(h.defId) : undefined;
    if (!h || !def || !sp) return { ok: false, reason: 'Introuvable' };
    if (!this.speciesUnlocked(speciesId)) return { ok: false, reason: 'Espèce verrouillée' };
    if (sp.biome !== def.biome) return { ok: false, reason: 'Biome incompatible' };
    if (h.animals.length >= def.capacity) return { ok: false, reason: 'Habitat plein' };
    return { ok: true };
  }

  adoptAnimal(habitatUid: string, speciesId: string, now = this.nowFn()): AnimalInstance | null {
    const check = this.canAdopt(habitatUid, speciesId);
    if (!check.ok) {
      this.toast(check.reason ?? 'Impossible', '⚠️', 'warn');
      return null;
    }
    const h = this.state.habitats.find((x) => x.uid === habitatUid)!;
    const animal: AnimalInstance = {
      uid: uid(this.state, 'a'),
      speciesId,
      bornAt: now,
      lastCollectedAt: now,
    };
    h.animals.push(animal);
    this.state.unlockedSpecies[speciesId] = true;
    this.addXp(5);
    this.refreshQuests();
    this.emitChanged();
    return animal;
  }

  // ---------- breeding ----------

  breedingFor(habitatUid: string): BreedingJob | undefined {
    return this.state.breeding.find((b) => b.habitatUid === habitatUid);
  }

  canStartBreeding(habitatUid: string, speciesId: string): { ok: boolean; reason?: string } {
    const h = this.state.habitats.find((x) => x.uid === habitatUid);
    const sp = this.speciesDef(speciesId);
    const def = h ? this.habitatDef(h.defId) : undefined;
    if (!h || !def || !sp) return { ok: false, reason: 'Introuvable' };
    if (h.animals.length < 2) return { ok: false, reason: 'Il faut 2 animaux' };
    if (h.animals.length >= def.capacity) return { ok: false, reason: 'Habitat plein' };
    if (sp.biome !== def.biome) return { ok: false, reason: 'Biome incompatible' };
    if (!this.speciesUnlocked(speciesId)) return { ok: false, reason: 'Espèce verrouillée' };
    if (this.breedingFor(habitatUid)) return { ok: false, reason: 'Élevage en cours' };
    return { ok: true };
  }

  startBreeding(habitatUid: string, speciesId: string, now = this.nowFn()): BreedingJob | null {
    const check = this.canStartBreeding(habitatUid, speciesId);
    if (!check.ok) {
      this.toast(check.reason ?? 'Impossible', '⚠️', 'warn');
      return null;
    }
    const sp = this.speciesDef(speciesId)!;
    const job: BreedingJob = {
      id: uid(this.state, 'b'),
      habitatUid,
      speciesId,
      startedAt: now,
      endsAt: now + sp.breedTimeSec * 1000,
      accelerated: false,
    };
    this.state.breeding.push(job);
    this.emitChanged();
    return job;
  }

  accelerateCost(job: BreedingJob, now = this.nowFn()): number {
    const remainingMin = Math.max(0, job.endsAt - now) / 60000;
    return Math.max(1, Math.ceil(remainingMin / 5));
  }

  accelerateBreeding(jobId: string, now = this.nowFn()): boolean {
    const s = this.state;
    const job = s.breeding.find((b) => b.id === jobId);
    if (!job || job.endsAt <= now) return false;
    const cost = this.accelerateCost(job, now);
    if (s.acorns < cost) {
      this.toast('Pas assez de glands', '🌰', 'warn');
      return false;
    }
    s.acorns -= cost;
    job.accelerated = true;
    job.endsAt = now;
    this.finishBreeding(now);
    return true;
  }

  finishBreeding(now = this.nowFn()): void {
    const s = this.state;
    const remaining: BreedingJob[] = [];
    let produced = false;
    for (const job of s.breeding) {
      if (job.endsAt > now) {
        remaining.push(job);
        continue;
      }
      const h = s.habitats.find((x) => x.uid === job.habitatUid);
      const def = h ? this.habitatDef(h.defId) : undefined;
      if (!h || !def || h.animals.length >= def.capacity) {
        remaining.push(job);
        continue;
      }
      const sp = this.speciesDef(job.speciesId);
      if (!sp) continue;
      h.animals.push({
        uid: uid(s, 'a'),
        speciesId: job.speciesId,
        bornAt: now,
        lastCollectedAt: now,
      });
      s.stats.animalsBred++;
      s.unlockedSpecies[job.speciesId] = true;
      produced = true;
      this.addXp(Math.max(10, Math.round(sp.breedTimeSec / 3)));
      this.toast(`Un bébé ${sp.name} est né !`, '🐣', 'good');
    }
    s.breeding = remaining;
    if (produced) {
      this.refreshQuests();
      this.emitChanged();
    }
  }

  // ---------- quests ----------

  private objectiveCurrent(quest: QuestDef, index: number): number {
    const obj = quest.objectives[index];
    const s = this.state;
    const animals = s.habitats.flatMap((h) => h.animals);
    switch (obj.type) {
      case 'placeHabitat': {
        if (!obj.target) return s.habitats.length;
        return s.habitats.filter((h) => h.defId === obj.target).length;
      }
      case 'placeAnimal': {
        if (!obj.target) return animals.length;
        return animals.filter((a) => a.speciesId === obj.target).length;
      }
      case 'collectCoins':
        return s.stats.coinsCollected;
      case 'spendCoins':
        return s.stats.coinsSpent;
      case 'breedAnimal':
        return s.stats.animalsBred;
      case 'reachLevel':
        return s.level;
    }
  }

  questView(questId: string): QuestView | null {
    const def = this.content.questById[questId];
    if (!def) return null;
    const objectives = def.objectives.map((obj, i) => {
      const current = Math.min(obj.count, this.objectiveCurrent(def, i));
      return { label: obj.label, current, target: obj.count, done: current >= obj.count };
    });
    return { def, objectives, ready: objectives.every((o) => o.done) };
  }

  activeQuests(): QuestView[] {
    return this.state.quests.active
      .map((id) => this.questView(id))
      .filter((q): q is QuestView => q !== null);
  }

  refreshQuests(): void {
    const s = this.state;
    const { active, completed } = s.quests;
    const available = this.content.quests
      .filter(
        (q) =>
          q.unlockLevel <= s.level &&
          !active.includes(q.id) &&
          !completed.includes(q.id) &&
          (!q.requires || completed.includes(q.requires)),
      )
      .sort((a, b) => a.unlockLevel - b.unlockLevel);
    while (active.length < this.content.progression.maxActiveQuests && available.length > 0) {
      active.push(available.shift()!.id);
    }
  }

  claimQuest(questId: string): boolean {
    const view = this.questView(questId);
    if (!view || !view.ready || !this.state.quests.active.includes(questId)) return false;
    const s = this.state;
    const rewards = view.def.rewards;
    s.coins += rewards.coins ?? 0;
    s.acorns += rewards.acorns ?? 0;
    s.quests.active = s.quests.active.filter((id) => id !== questId);
    s.quests.completed.push(questId);
    this.addXp(rewards.xp);
    this.toast(`Quête terminée : ${view.def.title}`, '🏆', 'good');
    this.refreshQuests();
    this.emitChanged();
    return true;
  }

  // ---------- tick ----------

  tick(now = this.nowFn(), force = false): void {
    const before = this.state.breeding.length;
    this.finishBreeding(now);
    const changed = force || this.state.breeding.length !== before;
    this.state.lastTick = now;
    if (changed) this.emitChanged();
  }

  biomeOf(h: PlacedHabitat): Biome | undefined {
    return this.habitatDef(h.defId)?.biome;
  }

  speciesOf(a: AnimalInstance): SpeciesDef | undefined {
    return this.speciesDef(a.speciesId);
  }

  totalAnimals(): number {
    return this.state.habitats.reduce((n, h) => n + h.animals.length, 0);
  }

  xpToNext(): { current: number; needed: number; ratio: number } {
    const s = this.state;
    const p = this.content.progression;
    const base = xpForLevel(p, s.level);
    const next = xpForLevel(p, s.level + 1);
    const needed = Math.max(1, next - base);
    const current = clamp(s.xp - base, 0, needed);
    return { current, needed, ratio: current / needed };
  }
}
