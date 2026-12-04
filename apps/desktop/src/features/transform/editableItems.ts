import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import type { Source } from '$src/shared/bindings/Source';
import { sizeOf } from '../sources/size/sizeOf';
import type { MovedItem } from './MovedItem';

/** The unlocked items among `ids`, which every joint transform edits. */
export function editableItems(
  scene: Scene,
  ids: readonly SceneItemId[],
  sources: readonly Source[],
): MovedItem[] {
  return scene.items
    .filter((item) => ids.includes(item.id) && !item.locked)
    .map((item) => ({
      id: item.id,
      transform: item.transform,
      source: sizeOf(item.source, sources),
    }));
}
