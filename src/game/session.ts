import { GameEngine } from '../core/engine';

/** Shared game engine singleton for the browser runtime. */
export const engine = GameEngine.load();
