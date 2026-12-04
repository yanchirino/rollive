import type { Area } from './Area';
import type { Size } from './Size';

export interface Guide {
  from: { x: number; y: number };
  to: { x: number; y: number };
  /** Canvas pixels, as the label shows them. */
  length: number;
}

/** Spacing guides: from each side of the item to the matching canvas edge, drawn only on
 * the sides where the item is inside the canvas. */
export function spacingGuides(a: Area, canvas: Size): Guide[] {
  const cx = a.x + a.width / 2;
  const cy = a.y + a.height / 2;
  const right = a.x + a.width;
  const bottom = a.y + a.height;
  const guides: Guide[] = [
    { from: { x: cx, y: 0 }, to: { x: cx, y: a.y }, length: a.y },
    { from: { x: cx, y: bottom }, to: { x: cx, y: canvas.height }, length: canvas.height - bottom },
    { from: { x: 0, y: cy }, to: { x: a.x, y: cy }, length: a.x },
    { from: { x: right, y: cy }, to: { x: canvas.width, y: cy }, length: canvas.width - right },
  ];
  return guides.filter((g) => g.length > 0).map((g) => ({ ...g, length: Math.round(g.length) }));
}
