import type { Transform } from '$src/shared/bindings/Transform';
import { outline } from './outline';
import { setTopLeft } from './setTopLeft';
import type { Size } from './Size';

const TURN = 360;

/** Adds `degrees` to the rotation, keeping the top-left corner of the turned frame's bounds. */
export function rotateBy(t: Transform, source: Size | undefined, degrees: number): Transform {
  const { x, y } = outline(t, source);
  let rotation = t.rotation + degrees;
  if (rotation >= TURN) rotation -= TURN;
  else if (rotation <= -TURN) rotation += TURN;
  return setTopLeft({ ...t, rotation }, source, [x, y]);
}
