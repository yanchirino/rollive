import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import { itemMatrix } from './itemMatrix';
import { pictureMatrix } from './pictureMatrix';
import type { Size } from './Size';

/** The same picture placed by scale, position and crop alone; what a box cut becomes explicit
 * crop. Unchanged without a box or until the source's size is known. */
export function unboxed(t: Transform, source: Size | undefined): Transform {
  if (t.bounds === 'none' || !source) return t;
  const { draw, uv } = itemMatrix(t, source);
  const [left, top, right, bottom] = uv;
  const free: Transform = {
    ...t,
    x: 0,
    y: 0,
    bounds: 'none',
    cropToBounds: false,
    scaleX: Math.hypot(draw.a, draw.b),
    scaleY: Math.hypot(draw.c, draw.d),
    crop: {
      left: Math.round(left * source.width),
      top: Math.round(top * source.height),
      right: Math.round((1 - right) * source.width),
      bottom: Math.round((1 - bottom) * source.height),
    },
  };
  const wanted = apply(pictureMatrix(t, source), [0, 0]);
  const now = apply(pictureMatrix(free, source), [0, 0]);
  return { ...free, x: wanted[0] - now[0], y: wanted[1] - now[1] };
}
