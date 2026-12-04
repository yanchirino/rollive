import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';

/** Whether `scene` already shows the source of guest slot `slot`. */
export function guestInScene(collection: SceneCollection, scene: SceneId, slot: number): boolean {
  const sources = new Set(
    collection.sources
      .filter((s) => s.kind.type === 'remoteGuest' && s.kind.slot === slot)
      .map((s) => s.id),
  );
  const items = collection.scenes.find((s) => s.id === scene)?.items ?? [];
  return items.some((item) => sources.has(item.source));
}
