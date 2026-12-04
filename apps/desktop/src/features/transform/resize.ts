import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import { ANCHOR_SHARE } from './ANCHOR_SHARE';
import { hasSide, type Handle } from './Handle';
import { croppedSize } from './itemArea';
import { itemSpace, type ItemSpace } from './itemSpace';
import type { Modifiers } from './Modifiers';
import type { Point } from './Point';
import { boundsOf } from './boundsOf';
import type { Size } from './Size';
import { SNAP_DISTANCE } from './SNAP_DISTANCE';
import { snapLines, snapOffset } from './snap';

const MIN_SIZE = 1;

/** Keeps `size` at the `base` aspect: corners follow the dominant side, side handles drive the
 * other dimension; then moves the dragged edges to match. */
function clampAspect(tl: Point, br: Point, handle: Handle, base: Size): Size {
  const ratio = base.width / base.height;
  let [width, height] = [br[0] - tl[0], br[1] - tl[1]];
  const sign = Math.sign(width) * Math.sign(height) < 0 ? -1 : 1;
  const corner = handle.length === 2;
  if (corner) {
    if (width / height < ratio) width = height * ratio * sign;
    else height = (width / ratio) * sign;
  } else if (hasSide(handle, 'n') || hasSide(handle, 's')) {
    width = height * ratio * sign;
  } else {
    height = (width / ratio) * sign;
  }
  [width, height] = [Math.round(width), Math.round(height)];
  if (hasSide(handle, 'w')) tl[0] = br[0] - width;
  else if (hasSide(handle, 'e')) br[0] = tl[0] + width;
  if (hasSide(handle, 'n')) tl[1] = br[1] - height;
  else if (hasSide(handle, 's')) br[1] = tl[1] + height;
  return { width, height };
}

/** Snaps the turned frame's bounds to the canvas and moves only the dragged edges by it. */
function snapEdges(tl: Point, br: Point, handle: Handle, space: ItemSpace, canvas: Size): void {
  const corners: Point[] = [tl, [br[0], tl[1]], br, [tl[0], br[1]]].map((p) =>
    apply(space.toCanvas, p as Point),
  );
  const shift = snapOffset(boundsOf(corners), snapLines(canvas), SNAP_DISTANCE);
  const [dx, dy] = space.delta(shift.dx, shift.dy);
  if (hasSide(handle, 'w')) tl[0] += dx;
  else if (hasSide(handle, 'e')) br[0] += dx;
  if (hasSide(handle, 'n')) tl[1] += dy;
  else if (hasSide(handle, 's')) br[1] += dy;
}

/** Drags the edges `handle` names along the item's own axes, keeping the opposite side fixed. An
 * item without a box scales keeping its proportions (Shift stretches); one with a box resizes
 * freely (Shift keeps its source's proportions). */
export function resize(
  start: Transform,
  handle: Handle,
  [dx, dy]: Point,
  keys: Modifiers,
  canvas: Size,
  source: Size | undefined,
): Transform {
  const unbounded = start.bounds === 'none';
  if (unbounded && !source) return start;
  const space = itemSpace(start, source);
  const [ix, iy] = space.delta(dx, dy);
  const tl: Point = [0, 0];
  const br: Point = [space.size.width, space.size.height];
  if (hasSide(handle, 'w')) tl[0] += ix;
  else if (hasSide(handle, 'e')) br[0] += ix;
  if (hasSide(handle, 'n')) tl[1] += iy;
  else if (hasSide(handle, 's')) br[1] += iy;
  if (!keys.control) snapEdges(tl, br, handle, space, canvas);
  const content = source && croppedSize(start, source);
  const base = (unbounded ? content : source) ?? space.size;
  let size: Size = { width: br[0] - tl[0], height: br[1] - tl[1] };
  if (unbounded !== keys.shift && base.width > 0 && base.height > 0) {
    size = clampAspect(tl, br, handle, base);
  }
  if (tl[0] > br[0]) [tl[0], br[0]] = [br[0], tl[0]];
  if (tl[1] > br[1]) [tl[1], br[1]] = [br[1], tl[1]];
  const width = Math.max(MIN_SIZE, Math.abs(size.width));
  const height = Math.max(MIN_SIZE, Math.abs(size.height));
  const anchor: Point = [
    tl[0] + ANCHOR_SHARE[start.posAlign.x] * (br[0] - tl[0]),
    tl[1] + ANCHOR_SHARE[start.posAlign.y] * (br[1] - tl[1]),
  ];
  const [x, y] = apply(space.toCanvas, anchor).map(Math.round) as Point;
  if (!unbounded) return { ...start, x, y, width, height };
  return {
    ...start,
    x,
    y,
    scaleX: content && content.width > 0 ? width / content.width : start.scaleX,
    scaleY: content && content.height > 0 ? height / content.height : start.scaleY,
  };
}
