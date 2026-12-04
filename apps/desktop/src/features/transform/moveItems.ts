import type { ItemTransform } from '$src/shared/bindings/ItemTransform';
import type { Area } from './Area';
import { boundsOf } from './boundsOf';
import { frameCorners } from './frameCorners';
import type { MovedItem } from './MovedItem';
import type { Size } from './Size';
import { SNAP_DISTANCE } from './SNAP_DISTANCE';
import { snapLines, snapOffset } from './snap';

/** Moves every item by the same offset; unless `control` is held the bounds of all of them
 * snap to the canvas and to `others`. Items may leave the canvas. */
export function moveItems(
  items: readonly MovedItem[],
  dx: number,
  dy: number,
  control: boolean,
  canvas: Size,
  others: readonly Area[],
): ItemTransform[] {
  const corners = items.flatMap((i) => frameCorners(i.transform, i.source));
  const moved = boundsOf(corners);
  const snap =
    control || corners.length === 0
      ? { dx: 0, dy: 0 }
      : snapOffset(
          { ...moved, x: moved.x + dx, y: moved.y + dy },
          snapLines(canvas, others),
          SNAP_DISTANCE,
        );
  return items.map(({ id, transform }) => ({
    item: id,
    transform: { ...transform, x: transform.x + dx + snap.dx, y: transform.y + dy + snap.dy },
  }));
}
