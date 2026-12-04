import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';
import { applySceneCommand } from '../setups/setupStore.svelte';

/** Shows guest slot `slot` in `scene`, reusing its source when one exists. */
export function addGuestToScene(
  collection: SceneCollection,
  scene: SceneId,
  slot: number,
  name: string,
): Promise<void> {
  const existing = collection.sources.find(
    (s) => s.kind.type === 'remoteGuest' && s.kind.slot === slot,
  );
  return applySceneCommand(
    existing
      ? { op: 'addReference', scene, source: existing.id }
      : { op: 'addSource', scene, name, kind: { type: 'remoteGuest', slot, followsGuest: true } },
  );
}
