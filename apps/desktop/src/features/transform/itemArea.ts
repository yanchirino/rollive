import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import type { Area } from './Area';
import { itemMatrix } from './itemMatrix';
import type { Size } from './Size';
import { NO_SOURCE } from './NO_SOURCE';

/** Source pixels left after the crop. */
export function croppedSize(t: Transform, source: Size): Size {
  const { left, top, right, bottom } = t.crop;
  return { width: source.width - left - right, height: source.height - top - bottom };
}

/** The item's frame before rotation: its box, or for an item without one, its source's size
 * times its scale (zero until the source has sent a frame), placed by its anchor. */
export function itemArea(t: Transform, source: Size | undefined): Area {
  const frame = itemMatrix({ ...t, rotation: 0 }, source ?? NO_SOURCE).frame;
  const [x, y] = apply(frame, [0, 0]);
  const [right, bottom] = apply(frame, [1, 1]);
  return { x, y, width: right - x, height: bottom - y };
}
