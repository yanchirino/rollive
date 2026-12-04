import type { Area } from './Area';
import type { Size } from './Size';

export interface SnapLines {
  xs: number[];
  ys: number[];
}

/** Shift that puts the closest of `edges` on one of `targets`, if within `distance`. */
function nearestShift(edges: number[], targets: number[], distance: number): number {
  let best = 0;
  let bestGap = distance;
  for (const edge of edges) {
    for (const target of targets) {
      const gap = Math.abs(target - edge);
      if (gap < bestGap) {
        bestGap = gap;
        best = target - edge;
      }
    }
  }
  return best;
}

/** Canvas edges and centre lines, plus the edges and centres of `others` (used when moving). */
export function snapLines(canvas: Size, others: readonly Area[] = []): SnapLines {
  const xs = [0, canvas.width / 2, canvas.width];
  const ys = [0, canvas.height / 2, canvas.height];
  for (const o of others) {
    xs.push(o.x, o.x + o.width / 2, o.x + o.width);
    ys.push(o.y, o.y + o.height / 2, o.y + o.height);
  }
  return { xs, ys };
}

/** Shift that lands the area's nearest edge or centre on a line within `distance`. */
export function snapOffset(
  a: Area,
  lines: SnapLines,
  distance: number,
): { dx: number; dy: number } {
  const xs = [a.x, a.x + a.width / 2, a.x + a.width];
  const ys = [a.y, a.y + a.height / 2, a.y + a.height];
  return { dx: nearestShift(xs, lines.xs, distance), dy: nearestShift(ys, lines.ys, distance) };
}
