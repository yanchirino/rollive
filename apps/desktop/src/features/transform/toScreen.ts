import type { Transform } from '$src/shared/bindings/Transform';
import { boxTransform } from './boxTransform';
import type { Size } from './Size';

export type ScreenMode = 'fit' | 'stretch';

/** "Fit to screen" / "Stretch to screen": a canvas-sized box of that type from the origin,
 * unscaled and unrotated, keeping the crop, flips and whether it crops to the box. */
export function toScreen(t: Transform, canvas: Size, mode: ScreenMode): Transform {
  return {
    ...boxTransform(0, 0, canvas.width, canvas.height),
    bounds: mode,
    crop: t.crop,
    flipX: t.flipX,
    flipY: t.flipY,
    cropToBounds: t.cropToBounds,
  };
}
