import { clamp } from '$src/shared/math/clamp';
import type { Align } from '$src/shared/bindings/Align';
import type { Transform } from '$src/shared/bindings/Transform';
import { apply } from './Affine';
import { hasSide, type Handle } from './Handle';
import { croppedSize } from './itemArea';
import { itemSpace } from './itemSpace';
import type { Point } from './Point';
import type { Side } from './Side';
import type { Size } from './Size';

/** Source pixels a crop always leaves on each axis. */
const MIN_LEFT = 2;

/** Where the anchor lands along one axis: on the dragged edge when it is the anchored side,
 * otherwise where it was. */
function anchorAt(align: Align, near: Side, far: Side, handle: Handle, edge: number, size: number) {
  if (align === 'start' && hasSide(handle, near)) return edge;
  if (align === 'end' && hasSide(handle, far)) return edge;
  if (align === 'end') return size;
  return align === 'center' ? size / 2 : 0;
}

/** Alt-dragging an edge trims source pixels from that side, measured along the item's axes. An
 * item without a box keeps what remains still on the canvas by moving its anchor. */
export function cropEdge(
  start: Transform,
  handle: Handle,
  [dx, dy]: Point,
  source: Size | undefined,
): Transform {
  const unbounded = start.bounds === 'none';
  if (unbounded && !source) return start;
  const space = itemSpace(start, source);
  const { width, height } = space.size;
  const content = source ? croppedSize(start, source) : space.size;
  const scale: Point = unbounded
    ? [start.scaleX, start.scaleY]
    : [
        content.width > 0 ? width / content.width : 1,
        content.height > 0 ? height / content.height : 1,
      ];
  const [ix, iy] = space.delta(dx, dy);
  const { crop } = start;
  let px = hasSide(handle, 'w') ? ix : width + ix;
  let py = hasSide(handle, 'n') ? iy : height + iy;
  px = clamp(px, -crop.left * scale[0], width + crop.right * scale[0]);
  py = clamp(py, -crop.top * scale[1], height + crop.bottom * scale[1]);
  const next = { ...crop };
  if (hasSide(handle, 'w')) {
    px = Math.min(px, width - MIN_LEFT * scale[0]);
    next.left += Math.round(px / scale[0]);
  } else if (hasSide(handle, 'e')) {
    px = Math.max(px, MIN_LEFT * scale[0]);
    next.right += Math.round((width - px) / scale[0]);
  }
  if (hasSide(handle, 'n')) {
    py = Math.min(py, height - MIN_LEFT * scale[1]);
    next.top += Math.round(py / scale[1]);
  } else if (hasSide(handle, 's')) {
    py = Math.max(py, MIN_LEFT * scale[1]);
    next.bottom += Math.round((height - py) / scale[1]);
  }
  if (!unbounded) return { ...start, crop: next };
  const anchor: Point = [
    anchorAt(start.posAlign.x, 'w', 'e', handle, px, width),
    anchorAt(start.posAlign.y, 'n', 's', handle, py, height),
  ];
  const [x, y] = apply(space.toCanvas, anchor).map(Math.round) as Point;
  return { ...start, crop: next, x, y };
}
