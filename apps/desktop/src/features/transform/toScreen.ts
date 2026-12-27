import type { Transform } from '$src/shared/bindings/Transform';
import { boxTransform } from './boxTransform';
import type { Size } from './Size';

export type ScreenMode = 'fit' | 'fill' | 'stretch';

/** Fits, fills or stretches the item over the whole canvas, unrotated, keeping its crop and
 * flips. What overflows the canvas stays part of the picture. */
export function toScreen(t: Transform, canvas: Size, mode: ScreenMode): Transform {
  return {
    ...boxTransform(0, 0, canvas.width, canvas.height),
    bounds: mode,
    crop: t.crop,
    flipX: t.flipX,
    flipY: t.flipY,
  };
}
