import type { Transform } from '$src/shared/bindings/Transform';
import type { Area } from './Area';
import { boundsOf } from './boundsOf';
import { frameCorners } from './frameCorners';
import type { Size } from './Size';

/** Axis-aligned bounds of the item's turned frame. */
export function outline(t: Transform, source: Size | undefined): Area {
  return boundsOf(frameCorners(t, source));
}
