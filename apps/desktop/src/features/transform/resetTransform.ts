import type { Transform } from '$src/shared/bindings/Transform';
import { boxTransform } from './boxTransform';

/** "Reset transform": native size at the canvas origin, no box, rotation, flip or crop. */
export function resetTransform(): Transform {
  return { ...boxTransform(0, 0, 0, 0), bounds: 'none' };
}
