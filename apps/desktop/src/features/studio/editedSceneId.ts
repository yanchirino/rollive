import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { SceneId } from '$src/shared/bindings/SceneId';

/** The scene the sources panel edits: the preview in studio mode, otherwise the program. */
export function editedSceneId(collection: SceneCollection, studioMode: boolean): SceneId {
  return studioMode ? (collection.preview ?? collection.program) : collection.program;
}
