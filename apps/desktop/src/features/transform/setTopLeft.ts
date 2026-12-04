import type { Transform } from '$src/shared/bindings/Transform';
import type { Point } from './Point';
import type { Size } from './Size';
import { outline } from './outline';

/** Moves the item so the top-left corner of its turned frame's bounds lands on `corner`. */
export function setTopLeft(t: Transform, source: Size | undefined, [x, y]: Point): Transform {
  const now = outline(t, source);
  return { ...t, x: t.x + x - now.x, y: t.y + y - now.y };
}
