export const METER_BAR_PX = 6;
export const METER_GAP_PX = 3;

export function meterHeight(channels: number): number {
  return Math.max(0, channels * (METER_BAR_PX + METER_GAP_PX) - METER_GAP_PX);
}
