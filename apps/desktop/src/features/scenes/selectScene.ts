import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';
import { applySceneCommand } from '../setups/setupStore.svelte';
import { studio } from '../studio/studioStore.svelte';

/** In studio mode a click cues the preview; otherwise it cuts to program. */
export function selectScene(scene: SceneId): Promise<void> {
  if (studio.studioMode) return applySceneCommand({ op: 'setPreview', scene });
  return applySceneCommand({ op: 'setProgram', scene }).then(() => {
    studio.programBlack = false;
  });
}

/** Puts what is cued on air on every canvas. */
export function takeCued({ preview, program }: SceneCollection): Promise<void> {
  return takeScene(preview ?? program);
}

export function takeScene(scene: SceneId): Promise<void> {
  return applySceneCommand({ op: 'take', scene }).then(() => {
    studio.programBlack = false;
  });
}
