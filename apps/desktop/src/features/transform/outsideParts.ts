import type { Transform } from '$src/shared/bindings/Transform';
import type { Area } from './Area';
import type { Size } from './Size';

/** The pieces of an item's `area` that lie outside the canvas, in canvas pixels; none when the
 * item is rotated, since the box is then no longer axis-aligned. */
export function outsideParts(t: Transform, area: Area, canvas: Size): Area[] {
  if (t.rotation !== 0) return [];
  const right = area.x + area.width;
  const bottom = area.y + area.height;
  const inTop = Math.max(area.y, 0);
  const inBottom = Math.min(bottom, canvas.height);
  const band = (x0: number, y0: number, x1: number, y1: number): Area => ({
    x: x0,
    y: y0,
    width: x1 - x0,
    height: y1 - y0,
  });
  return [
    band(area.x, area.y, right, Math.min(bottom, 0)),
    band(area.x, Math.max(area.y, canvas.height), right, bottom),
    band(area.x, inTop, Math.min(right, 0), inBottom),
    band(Math.max(area.x, canvas.width), inTop, right, inBottom),
  ].filter((part) => part.width > 0 && part.height > 0);
}
