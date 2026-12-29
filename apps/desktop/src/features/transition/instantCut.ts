import type { TransitionId } from '$src/shared/bindings/TransitionId';

export const INSTANT_CUT_ID = '00000000-0000-0000-0000-000000000000' as TransitionId;

export function isInstantCut(id: TransitionId): boolean {
  return id === INSTANT_CUT_ID;
}
