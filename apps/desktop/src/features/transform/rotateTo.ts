import type { Transform } from '$src/shared/bindings/Transform';
import { apply, rotate } from './Affine';
import { itemMatrix } from './itemMatrix';
import type { Modifiers } from './Modifiers';
import type { Point } from './Point';
import type { Size } from './Size';
import { NO_SOURCE } from './NO_SOURCE';

const QUARTER = 90;
const SOFT_STEP = 45;
const SOFT_REACH = 5;
const SHIFT_STEP = 15;
const SHIFT_REACH = 7.5;
// Angles are measured from straight up, so atan2 plus a quarter turn spans (-90°, 270°].
const SOFT_TARGETS = Array.from({ length: 9 }, (_, i) => i * SOFT_STEP - QUARTER);
const SHIFT_TARGETS = Array.from(
  { length: 360 / SHIFT_STEP + 1 },
  (_, i) => i * SHIFT_STEP - QUARTER,
);

function snapTo(angle: number, targets: readonly number[], reach: number): number {
  let snapped = angle;
  for (const target of targets) if (Math.abs(angle - target) < reach) snapped = target;
  return snapped;
}

/** Turns the item around its frame's centre towards `pointer`, moving its anchor with it. Without
 * modifiers it sticks near its starting angle and 45° steps; Shift sticks to 15° steps. */
export function rotateTo(
  start: Transform,
  source: Size | undefined,
  pointer: Point,
  keys: Modifiers,
): Transform {
  const centre = apply(itemMatrix(start, source ?? NO_SOURCE).frame, [0.5, 0.5]);
  const offset = apply(rotate(-start.rotation), [start.x - centre[0], start.y - centre[1]]);
  let angle =
    (Math.atan2(pointer[1] - centre[1], pointer[0] - centre[0]) * 180) / Math.PI + QUARTER;
  if (keys.shift) angle = snapTo(angle, SHIFT_TARGETS, SHIFT_REACH);
  else if (!keys.control) angle = snapTo(angle, [start.rotation, ...SOFT_TARGETS], SOFT_REACH);
  const [x, y] = apply(rotate(angle), offset);
  return { ...start, rotation: angle, x: centre[0] + x, y: centre[1] + y };
}
