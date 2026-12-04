import type { Handle } from './Handle';

export type DragMode =
  | { type: 'move' }
  | { type: 'resize'; handle: Handle }
  | { type: 'crop'; handle: Handle }
  | { type: 'rotate' };

/** A drag that starts on a handle rather than the item's body. */
export type HandleMode = Exclude<DragMode, { type: 'move' }>;
