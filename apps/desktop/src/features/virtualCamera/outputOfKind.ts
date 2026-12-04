import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';
import { listedScenes } from '../scenes/listedScenes';
import { VirtualCameraOutputKind } from './VirtualCameraOutputKind';

/** An output of `kind`; a scene or source output starts on the first one, if any. */
export function outputOfKind(
  kind: VirtualCameraOutputKind,
  collection: SceneCollection,
): VirtualCameraOutput | null {
  if (kind === VirtualCameraOutputKind.Scene) {
    const scene = listedScenes(collection)[0];
    return scene ? { type: kind, id: scene.id } : null;
  }
  if (kind === VirtualCameraOutputKind.Source) {
    const source = collection.sources[0];
    return source ? { type: kind, id: source.id } : null;
  }
  return { type: kind };
}
