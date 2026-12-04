import type { Handle } from './Handle';

/** One edge of an item's frame. */
export type Side = typeof Handle.N | typeof Handle.S | typeof Handle.E | typeof Handle.W;
