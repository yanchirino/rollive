import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import { pictureMatrix } from './pictureMatrix';
import type { Point } from './Point';
import type { Size } from './Size';

const UNIT_CORNERS: readonly Point[] = [
  [0, 0],
  [1, 0],
  [1, 1],
  [0, 1],
];

/** The corners of the item's picture on the canvas, clockwise from its own top-left. */
export function frameCorners(t: Transform, source: Size | undefined): Point[] {
  const picture = pictureMatrix(t, source);
  return UNIT_CORNERS.map((corner) => apply(picture, corner));
}
