import type { Scene } from '$src/shared/bindings/Scene';
import type { Source } from '$src/shared/bindings/Source';
import type { CenterAxis } from './CenterAxis';
import type { Size } from './Size';
import { centerItems } from './centerItems';
import { commitTransforms } from './commitTransforms';
import { editableItems } from './editableItems';
import { selectedIn } from './selection.svelte';

/** Centers every selected, unlocked item of `scene` on `axis` of the canvas, as one undo step. */
export function centerSelected(
  scene: Scene,
  sources: readonly Source[],
  canvas: Size,
  axis: CenterAxis,
): Promise<void> {
  const items = editableItems(scene, selectedIn(scene.id), sources);
  return commitTransforms(scene.id, centerItems(items, canvas, axis));
}
