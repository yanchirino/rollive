import { BITS_PER_BYTE, MS_PER_SECOND, PERCENT } from '$src/shared/units/units';
const BITS_PER_KBIT = 1000;

/** Average kbit/s between two byte counters sampled `ms` apart. */
export function bitrateKbps(previousBytes: number, bytes: number, ms: number): number {
  if (ms <= 0) return 0;
  const bits = Math.max(0, bytes - previousBytes) * BITS_PER_BYTE;
  return Math.round((bits * MS_PER_SECOND) / ms / BITS_PER_KBIT);
}

/** Share of packets lost, in percent. */
export function droppedPercent(dropped: number, sent: number): number {
  const total = dropped + sent;
  return total === 0 ? 0 : (dropped / total) * PERCENT;
}
