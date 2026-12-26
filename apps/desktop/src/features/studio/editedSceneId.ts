import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';
import { StudioCanvas } from './StudioCanvas';

/**
 * The scene the sources panel edits on `canvas`: its preview in studio mode, otherwise its program.
 * Without a vertical canvas it is always the main one.
 */
export function editedSceneId(
  collection: SceneCollection,
  studioMode: boolean,
  canvas: StudioCanvas = StudioCanvas.Main,
): SceneId {
  const { program, preview } =
    (canvas === StudioCanvas.Vertical && collection.vertical) || collection;
  return studioMode ? (preview ?? program) : program;
}
