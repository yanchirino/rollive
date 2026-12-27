import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import type { Area } from './Area';
import { pictureMatrix } from './pictureMatrix';
import type { Size } from './Size';

/** Source pixels left after the crop. */
export function croppedSize(t: Transform, source: Size): Size {
  const { left, top, right, bottom } = t.crop;
  return { width: source.width - left - right, height: source.height - top - bottom };
}

/** The picture the item shows, before rotation: what its crop leaves, at the size and place its
 * scale or box gives it. Until the source has sent a frame, its box, or nothing without one. */
export function itemArea(t: Transform, source: Size | undefined): Area {
  const picture = pictureMatrix({ ...t, rotation: 0 }, source);
  const [x, y] = apply(picture, [0, 0]);
  const [right, bottom] = apply(picture, [1, 1]);
  return { x, y, width: right - x, height: bottom - y };
}
