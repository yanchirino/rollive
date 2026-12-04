import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';

interface Selection {
  scene: SceneId | null;
  items: SceneItemId[];
}

/** Items selected on the canvas and in the sources panel, by stable id. */
export const selection = $state<Selection>({ scene: null, items: [] });

export function select(scene: SceneId, items: readonly SceneItemId[]): void {
  selection.scene = scene;
  selection.items = [...items];
}

export function toggleSelected(scene: SceneId, item: SceneItemId): void {
  const current = selection.scene === scene ? selection.items : [];
  select(scene, current.includes(item) ? current.filter((id) => id !== item) : [...current, item]);
}

export function selectedIn(scene: SceneId): SceneItemId[] {
  return selection.scene === scene ? selection.items : [];
}
