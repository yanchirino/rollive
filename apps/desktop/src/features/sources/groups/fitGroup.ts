import type { SceneId } from '$src/shared/bindings/SceneId';
import { applySceneCommand, setups } from '../../setups/setupStore.svelte';
import { currentSizes } from '../size/currentSizes';

/** A group's box follows its items, so editing one of them refits the group. */
export async function fitGroup(scene: SceneId): Promise<void> {
  const edited = setups.active?.scenes.scenes.find((s) => s.id === scene);
  if (edited?.kind !== 'group') return;
  await applySceneCommand({ op: 'resizeGroup', scene, sizes: currentSizes() });
}
