import { GameEngine } from '../core/engine';
import type { ContentDB } from '../core/content';

/** Shared game engine singleton, initialised in main.ts after content loads. */
export let engine: GameEngine;

export function initSession(content: ContentDB): GameEngine {
  engine = GameEngine.load(content);
  return engine;
}
