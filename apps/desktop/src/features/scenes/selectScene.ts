import type { SceneId } from '$src/shared/bindings/SceneId';
import { applySceneCommand } from '../setups/setupStore.svelte';
import { studio } from '../studio/studioStore.svelte';

/** In studio mode a click cues the preview; otherwise it cuts to program. */
export function selectScene(scene: SceneId): Promise<void> {
  return studio.studioMode
    ? applySceneCommand({ op: 'setPreview', scene })
    : applySceneCommand({ op: 'setProgram', scene });
}

export function takeScene(scene: SceneId): Promise<void> {
  return applySceneCommand({ op: 'take', scene });
}
