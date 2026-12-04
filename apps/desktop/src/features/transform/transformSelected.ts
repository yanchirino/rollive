import type { Scene } from '$src/shared/bindings/Scene';
import type { Source } from '$src/shared/bindings/Source';
import type { Transform } from '$src/shared/bindings/Transform';
import type { MovedItem } from './MovedItem';
import { commitTransforms } from './commitTransforms';
import { editableItems } from './editableItems';
import { selectedIn } from './selection.svelte';

/** Gives every selected, unlocked item of `scene` its own new transform, as one undo step. */
export function transformSelected(
  scene: Scene,
  sources: readonly Source[],
  change: (item: MovedItem) => Transform,
): Promise<void> {
  const items = editableItems(scene, selectedIn(scene.id), sources);
  return commitTransforms(
    scene.id,
    items.map((item) => ({ item: item.id, transform: change(item) })),
  );
}
