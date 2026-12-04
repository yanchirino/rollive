import type { ItemTransform } from '$src/shared/bindings/ItemTransform';
import { boundsOf } from './boundsOf';
import { CenterAxis } from './CenterAxis';
import { frameCorners } from './frameCorners';
import type { MovedItem } from './MovedItem';
import { outline } from './outline';
import { setTopLeft } from './setTopLeft';
import type { Size } from './Size';

/** Shifts the items together so the bounds of all of them sit on the canvas centre; vertical
 * centring keeps each x, horizontal keeps each y. Items with no size are left alone. */
export function centerItems(
  items: readonly MovedItem[],
  canvas: Size,
  axis: CenterAxis,
): ItemTransform[] {
  const sized = items.filter((i) => {
    const area = outline(i.transform, i.source);
    return area.width > 0 && area.height > 0;
  });
  if (sized.length === 0) return [];
  const all = boundsOf(sized.flatMap((i) => frameCorners(i.transform, i.source)));
  const dx = canvas.width / 2 - (all.x + all.width / 2);
  const dy = canvas.height / 2 - (all.y + all.height / 2);
  return sized.map(({ id, transform, source }) => {
    const { x, y } = outline(transform, source);
    const corner: [number, number] = [
      axis === CenterAxis.Vertical ? x : x + dx,
      axis === CenterAxis.Horizontal ? y : y + dy,
    ];
    return { item: id, transform: setTopLeft(transform, source, corner) };
  });
}
