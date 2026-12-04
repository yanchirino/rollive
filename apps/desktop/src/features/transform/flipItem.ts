import type { Transform } from '$src/shared/bindings/Transform';
import { FlipAxis } from './FlipAxis';

/** Mirrors the picture inside its frame, so the frame's bounds stay where they were. */
export function flipItem(t: Transform, axis: FlipAxis): Transform {
  return axis === FlipAxis.Horizontal ? { ...t, flipX: !t.flipX } : { ...t, flipY: !t.flipY };
}
