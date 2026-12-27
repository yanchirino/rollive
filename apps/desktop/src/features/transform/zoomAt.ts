import { clamp } from '$src/shared/math/clamp';
import type { Transform } from '$src/shared/bindings/Transform';
import type { Point } from './Point';
import type { Size } from './Size';
import { unboxed } from './unboxed';

const MIN_SCALE = 0.01;
const MAX_SCALE = 100;

/** Scales the item by `factor` keeping its proportions, with the canvas point `at` still. */
export function zoomAt(
  t: Transform,
  source: Size | undefined,
  factor: number,
  [px, py]: Point,
): Transform {
  const start = unboxed(t, source);
  const boxed = start.bounds !== 'none';
  const least = Math.min(start.scaleX, start.scaleY);
  const most = Math.max(start.scaleX, start.scaleY);
  const by = boxed ? factor : clamp(factor, MIN_SCALE / least, MAX_SCALE / most);
  const moved = { ...start, x: px + (start.x - px) * by, y: py + (start.y - py) * by };
  return boxed
    ? { ...moved, width: start.width * by, height: start.height * by }
    : { ...moved, scaleX: start.scaleX * by, scaleY: start.scaleY * by };
}
