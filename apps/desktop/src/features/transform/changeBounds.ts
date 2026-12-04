import type { Bounds } from '$src/shared/bindings/Bounds';
import type { Transform } from '$src/shared/bindings/Transform';
import { croppedSize, itemArea } from './itemArea';
import type { Size } from './Size';

/** Switches the bounding box type without moving or resizing the item on the canvas. */
export function changeBounds(t: Transform, bounds: Bounds, source: Size | undefined): Transform {
  const area = itemArea(t, source);
  if (bounds !== 'none') {
    return t.bounds === 'none' && source
      ? { ...t, bounds, width: area.width, height: area.height }
      : { ...t, bounds };
  }
  if (t.bounds === 'none' || !source) return { ...t, bounds };
  const content = croppedSize(t, source);
  return { ...t, bounds, scaleX: area.width / content.width, scaleY: area.height / content.height };
}
