import { drawMeter } from '$src/features/mixer/drawMeter';
import type { MeterColors } from '$src/features/mixer/MeterColors';
import { METER_BAR_PX, METER_GAP_PX, meterHeight } from '$src/features/mixer/meterGeometry';
import { METER_MIN_DB } from '$src/features/mixer/meterScale';
import { asContext, fakeCanvasContext } from '$tests/support/fakeCanvasContext';

const colors: MeterColors = { track: 'track', ok: 'ok', warn: 'warn', clip: 'clip' };
const WIDTH = 600;

test('meter height stacks bars with gaps', () => {
  expect(meterHeight(0)).toBe(0);
  expect(meterHeight(2)).toBe(2 * METER_BAR_PX + METER_GAP_PX);
});

test('draws track, gradient level, zone-coloured hold and input clip per channel', () => {
  const { context, rects, stops, gradient } = fakeCanvasContext();
  drawMeter(
    asContext(context),
    [
      { peak: -30, peakHold: -12, inputPeakHold: -3 },
      { peak: METER_MIN_DB, peakHold: METER_MIN_DB, inputPeakHold: METER_MIN_DB },
    ],
    colors,
    WIDTH,
  );
  expect(context.clearRect).toHaveBeenCalledWith(0, 0, WIDTH, meterHeight(2));
  expect(stops.map(([, color]) => color)).toEqual(['ok', 'warn', 'clip']);
  expect(stops.every(([offset]) => offset > 0 && offset <= 1)).toBe(true);
  const second = METER_BAR_PX + METER_GAP_PX;
  expect(rects).toEqual([
    { style: 'track', x: 0, y: 0, width: WIDTH, height: METER_BAR_PX },
    { style: gradient, x: 0, y: 0, width: WIDTH / 2, height: METER_BAR_PX },
    { style: 'warn', x: WIDTH * 0.8 - 2, y: 0, width: 2, height: METER_BAR_PX },
    { style: 'clip', x: WIDTH - 4, y: 0, width: 4, height: METER_BAR_PX },
    { style: 'track', x: 0, y: second, width: WIDTH, height: METER_BAR_PX },
    { style: gradient, x: 0, y: second, width: 0, height: METER_BAR_PX },
  ]);
});
