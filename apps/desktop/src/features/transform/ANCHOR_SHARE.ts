import type { Align } from '$src/shared/bindings/Align';

/** Where an item's anchor sits along an axis, as a share of its size. */
export const ANCHOR_SHARE: Record<Align, number> = { start: 0, center: 0.5, end: 1 };
