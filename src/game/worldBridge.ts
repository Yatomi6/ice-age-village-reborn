import { Emitter } from '../core/emitter';

export interface WorldBridgeEvents {
  selectHabitat: { uid: string | null };
  requestPlacement: { defId: string };
  placementModeChanged: { active: boolean; defId?: string };
  centerOnHabitat: { uid: string };
}

export const worldBus = new Emitter<WorldBridgeEvents>();
