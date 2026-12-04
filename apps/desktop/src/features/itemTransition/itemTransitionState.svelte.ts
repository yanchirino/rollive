import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import type { TransitionPhase } from './TransitionPhase';

interface EditedTransition {
  scene: SceneId;
  item: SceneItemId;
  phase: TransitionPhase;
}

/** The item whose show or hide transition is being edited, if any. */
export const itemTransitionDialog = $state<{ open: EditedTransition | null }>({ open: null });

export function openItemTransition(scene: SceneId, item: SceneItemId, phase: TransitionPhase) {
  itemTransitionDialog.open = { scene, item, phase };
}

export function closeItemTransition(): void {
  itemTransitionDialog.open = null;
}
