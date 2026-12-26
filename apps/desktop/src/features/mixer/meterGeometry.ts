import type { MeterSize } from './MeterSize';

export function meterHeight(channels: number, { bar, gap }: MeterSize): number {
  return Math.max(0, channels * (bar + gap) - gap);
}
