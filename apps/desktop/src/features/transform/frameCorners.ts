import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import { itemMatrix } from './itemMatrix';
import type { Point } from './Point';
import type { Size } from './Size';
import { NO_SOURCE } from './NO_SOURCE';

const UNIT_CORNERS: readonly Point[] = [
  [0, 0],
  [1, 0],
  [1, 1],
  [0, 1],
];

/** The item's frame corners on the canvas, clockwise from its own top-left. */
export function frameCorners(t: Transform, source: Size | undefined): Point[] {
  const frame = itemMatrix(t, source ?? NO_SOURCE).frame;
  return UNIT_CORNERS.map((corner) => apply(frame, corner));
}
