import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';

/** The scene on air in `collection`. */
export function programScene(collection: SceneCollection): Scene | undefined {
  return collection.scenes.find((s) => s.id === collection.program);
}
