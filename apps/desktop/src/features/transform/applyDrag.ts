import type { Transform } from '$src/shared/bindings/Transform';
import type { HandleMode } from './DragMode';
import type { Modifiers } from './Modifiers';
import type { Point } from './Point';
import type { Size } from './Size';
import { cropEdge } from './cropEdge';
import { resize } from './resize';
import { rotateTo } from './rotateTo';
import { unboxed } from './unboxed';

export interface DragInput extends Modifiers {
  dx: number;
  dy: number;
  pointer: Point;
}

export interface DragContext {
  canvas: Size;
  /** Pixel size of the item's source, once it has sent a frame. */
  source: Size | undefined;
}

/** New transform of the one item a handle gesture edits; all values are canvas pixels. Its box, if
 * it had one, gives way to the scale the gesture sets. */
export function applyDrag(
  start: Transform,
  mode: HandleMode,
  input: DragInput,
  ctx: DragContext,
): Transform {
  const delta: Point = [input.dx, input.dy];
  switch (mode.type) {
    case 'resize':
      return resize(unboxed(start, ctx.source), mode.handle, delta, input, ctx.canvas, ctx.source);
    case 'crop':
      return cropEdge(unboxed(start, ctx.source), mode.handle, delta, ctx.source);
    case 'rotate':
      return rotateTo(start, ctx.source, input.pointer, input);
  }
}
