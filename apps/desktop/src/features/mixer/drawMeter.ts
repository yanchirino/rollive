import type { MeterChannel } from './MeterChannel';
import type { MeterColors } from './MeterColors';
import type { MeterSize } from './MeterSize';
import { meterHeight } from './meterGeometry';
import { METER_MIN_DB, METER_ZONES, scaleOf, zoneOf } from './meterScale';

const HOLD_PX = 2;
const UNLIT_ALPHA = 0.2;

/** Paints one segmented bar per channel in CSS pixels; the caller scales the context to the device. */
export function drawMeter(
  context: CanvasRenderingContext2D,
  channels: readonly MeterChannel[],
  colors: MeterColors,
  width: number,
  size: MeterSize,
): void {
  const { bar, gap, pitch, segmentGap } = size;
  const height = meterHeight(channels.length, size);
  const top = (index: number) => index * (bar + gap);
  context.clearRect(0, 0, width, height);

  channels.forEach(({ peak }, index) => {
    // Whole segments light up, like the lamps of a hardware meter.
    const lit = Math.round((scaleOf(peak) * width) / pitch) * pitch;
    for (const { zone, from, to } of METER_ZONES) {
      const start = scaleOf(from) * width;
      const end = scaleOf(to) * width;
      context.fillStyle = colors[zone];
      context.globalAlpha = UNLIT_ALPHA;
      context.fillRect(start, top(index), end - start, bar);
      context.globalAlpha = 1;
      if (lit > start) context.fillRect(start, top(index), Math.min(lit, end) - start, bar);
    }
  });

  for (let x = pitch - segmentGap; x < width; x += pitch) {
    context.clearRect(x, 0, segmentGap, height);
  }

  channels.forEach(({ peakHold }, index) => {
    if (peakHold <= METER_MIN_DB) return;
    context.fillStyle = colors[zoneOf(peakHold)];
    const x = Math.max(0, scaleOf(peakHold) * width - HOLD_PX);
    context.fillRect(x, top(index), HOLD_PX, bar);
  });
}
