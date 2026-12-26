/** The gap between rows nearest to `y`: 0 is above the first, `middles.length` below the last. */
export function dropSlot(middles: readonly number[], y: number): number {
  return middles.filter((middle) => middle < y).length;
}

/** The index the row at `from` ends up with when dropped in the gap `slot`. */
export function slotTarget(from: number, slot: number): number {
  return slot > from ? slot - 1 : slot;
}
