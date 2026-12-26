import type { Scene } from '$src/shared/bindings/Scene';
import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import { StudioCanvas } from '../studio/StudioCanvas';

/** The scenes the user switches between on `canvas`; group scenes belong to their group. */
export function listedScenes(
  collection: SceneCollection,
  canvas: StudioCanvas = StudioCanvas.Main,
): Scene[] {
  const kind = canvas === StudioCanvas.Vertical ? 'vertical' : 'scene';
  return collection.scenes.filter((scene) => scene.kind === kind);
}
