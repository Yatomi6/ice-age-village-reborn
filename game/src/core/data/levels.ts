import type { ProgressionDef } from '../content';

/** Total XP required to reach a given level (level 1 = 0 XP). */
export function xpForLevel(p: ProgressionDef, level: number): number {
  if (level <= 1) return 0;
  let total = 0;
  for (let l = 2; l <= level; l++) {
    total += Math.max(1, Math.round(p.xpBase * Math.pow(l - 1, p.xpExponent)));
  }
  return total;
}

export function levelFromXp(p: ProgressionDef, xp: number): number {
  let level = 1;
  while (level < p.maxLevel && xp >= xpForLevel(p, level + 1)) level++;
  return level;
}

export function xpProgress(p: ProgressionDef, xp: number): {
  level: number;
  current: number;
  needed: number;
  ratio: number;
} {
  const level = levelFromXp(p, xp);
  if (level >= p.maxLevel) return { level, current: 1, needed: 1, ratio: 1 };
  const base = xpForLevel(p, level);
  const next = xpForLevel(p, level + 1);
  const current = xp - base;
  const needed = Math.max(1, next - base);
  return { level, current, needed, ratio: current / needed };
}
