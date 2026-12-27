import type { Bounds } from '$src/shared/bindings/Bounds';
import type { Transform } from '$src/shared/bindings/Transform';
import { itemArea } from './itemArea';
import type { Size } from './Size';
import { unboxed } from './unboxed';

/** Switches the bounding box type without moving or resizing the item on the canvas. */
export function changeBounds(t: Transform, bounds: Bounds, source: Size | undefined): Transform {
  if (bounds === 'none') return { ...unboxed(t, source), bounds };
  if (t.bounds !== 'none' || !source) return { ...t, bounds };
  const { width, height } = itemArea(t, source);
  return { ...t, bounds, width, height };
}
