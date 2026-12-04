import type { Transform } from '$src/shared/bindings/Transform';
import { andThen, apply, rotate, translate, type Affine } from './Affine';
import { itemArea } from './itemArea';
import { itemMatrix } from './itemMatrix';
import type { Size } from './Size';
import { NO_SOURCE } from './NO_SOURCE';

/** The item's frame as an unrotated rectangle `[0, size]` whose top-left corner is the frame's
 * turned top-left corner on the canvas; edge gestures measure the pointer in this space. */
export interface ItemSpace {
  size: Size;
  toCanvas: Affine;
  /** Turns a canvas offset into the item's axes. */
  delta: (dx: number, dy: number) => [number, number];
}

export function itemSpace(t: Transform, source: Size | undefined): ItemSpace {
  const area = itemArea(t, source);
  const corner = apply(itemMatrix(t, source ?? NO_SOURCE).frame, [0, 0]);
  const toCanvas = andThen(rotate(t.rotation), translate(corner[0], corner[1]));
  const back = rotate(-t.rotation);
  return {
    size: { width: area.width, height: area.height },
    toCanvas,
    delta: (dx, dy) => apply(back, [dx, dy]),
  };
}
