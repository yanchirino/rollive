import type { Transform } from '$src/shared/bindings/Transform';
import { andThen, scale, type Affine } from './Affine';
import { itemMatrix } from './itemMatrix';
import { NO_SOURCE } from './NO_SOURCE';
import type { Size } from './Size';

/** Maps the unit square onto the picture the item shows after its crop, unflipped. Until its
 * source has sent a frame, onto its box. */
export function pictureMatrix(t: Transform, source: Size | undefined): Affine {
  const upright = { ...t, flipX: false, flipY: false };
  if (!source) return itemMatrix(upright, NO_SOURCE).frame;
  const { draw, content } = itemMatrix(upright, source);
  return andThen(scale(content.width, content.height), draw);
}
