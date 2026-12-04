import type { ItemTransform } from '$src/shared/bindings/ItemTransform';
import type { SceneId } from '$src/shared/bindings/SceneId';
import { applySceneCommand } from '../setups/setupStore.svelte';
import { fitGroup } from '../sources/groups/fitGroup';

/** Saves new transforms as one undo step. */
export async function commitTransforms(
  scene: SceneId,
  items: readonly ItemTransform[],
): Promise<void> {
  const [only] = items;
  if (!only) return;
  await applySceneCommand(
    items.length === 1
      ? { op: 'setTransform', scene, item: only.item, transform: only.transform }
      : { op: 'setTransforms', scene, items: [...items] },
  );
  await fitGroup(scene);
}
