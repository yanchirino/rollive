/** Share of `total` frames that `part` represents, in percent. */
export function framePercent(part: number, total: number): number {
  return total <= 0 ? 0 : (part / total) * 100;
}
