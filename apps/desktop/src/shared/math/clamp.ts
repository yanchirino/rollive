/** `value` limited to `[min, max]`; NaN, as from an unparsable input, becomes `min`. */
export function clamp(value: number, min: number, max: number): number {
  return Number.isNaN(value) ? min : Math.min(max, Math.max(min, value));
}
