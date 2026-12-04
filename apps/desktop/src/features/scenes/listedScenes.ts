import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';

/** The scenes the user switches between; group scenes, kept last, belong to their group. */
export function listedScenes(collection: SceneCollection): Scene[] {
  return collection.scenes.filter((scene) => scene.kind === 'scene');
}
