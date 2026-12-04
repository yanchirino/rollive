import type { Area } from './Area';
import type { Point } from './Point';

function project(points: readonly Point[], [ax, ay]: Point): [number, number] {
  const dots = points.map(([x, y]) => x * ax + y * ay);
  return [Math.min(...dots), Math.max(...dots)];
}

/** Whether a convex quad overlaps an axis-aligned area, by separating axes. */
export function touchesArea(quad: readonly Point[], area: Area): boolean {
  const rect: Point[] = [
    [area.x, area.y],
    [area.x + area.width, area.y],
    [area.x + area.width, area.y + area.height],
    [area.x, area.y + area.height],
  ];
  const edges = quad.map(([x, y], n): Point => {
    const [nx, ny] = quad[(n + 1) % quad.length] ?? [x, y];
    return [y - ny, nx - x];
  });
  const axes: Point[] = [[1, 0], [0, 1], ...edges];
  return axes.every((axis) => {
    const [a0, a1] = project(quad, axis);
    const [b0, b1] = project(rect, axis);
    return a1 >= b0 && b1 >= a0;
  });
}
