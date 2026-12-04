import type { MeterChannel } from './MeterChannel';
import type { MeterColors } from './MeterColors';
import { METER_BAR_PX, METER_GAP_PX, meterHeight } from './meterGeometry';
import { CLIP_DB, METER_MAX_DB, METER_MIN_DB, WARN_DB, scaleOf, zoneOf } from './meterScale';

const HOLD_PX = 2;
const INPUT_CLIP_PX = 4;
const ZONE_BLEND_DB = 8;
const HALF = 2;

/** Paints one bar per channel in CSS pixels; the caller scales the context to the device. */
export function drawMeter(
  context: CanvasRenderingContext2D,
  channels: readonly MeterChannel[],
  colors: MeterColors,
  width: number,
): void {
  context.clearRect(0, 0, width, meterHeight(channels.length));
  const gradient = context.createLinearGradient(0, 0, width, 0);
  gradient.addColorStop(scaleOf(WARN_DB - ZONE_BLEND_DB), colors.ok);
  gradient.addColorStop(scaleOf(CLIP_DB - ZONE_BLEND_DB / HALF), colors.warn);
  gradient.addColorStop(scaleOf(METER_MAX_DB), colors.clip);

  channels.forEach((channel, index) => {
    const y = index * (METER_BAR_PX + METER_GAP_PX);
    context.fillStyle = colors.track;
    context.fillRect(0, y, width, METER_BAR_PX);
    context.fillStyle = gradient;
    context.fillRect(0, y, scaleOf(channel.peak) * width, METER_BAR_PX);
    if (channel.peakHold > METER_MIN_DB) {
      context.fillStyle = colors[zoneOf(channel.peakHold)];
      const x = Math.max(0, scaleOf(channel.peakHold) * width - HOLD_PX);
      context.fillRect(x, y, HOLD_PX, METER_BAR_PX);
    }
    if (zoneOf(channel.inputPeakHold) === 'clip') {
      context.fillStyle = colors.clip;
      context.fillRect(width - INPUT_CLIP_PX, y, INPUT_CLIP_PX, METER_BAR_PX);
    }
  });
}
