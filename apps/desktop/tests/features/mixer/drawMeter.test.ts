import { drawMeter } from '$src/features/mixer/drawMeter';
import type { MeterColors } from '$src/features/mixer/MeterColors';
import type { MeterSize } from '$src/features/mixer/MeterSize';
import { meterHeight } from '$src/features/mixer/meterGeometry';
import { METER_MIN_DB } from '$src/features/mixer/meterScale';
import { asContext, fakeCanvasContext } from '$tests/support/fakeCanvasContext';

const colors: MeterColors = { ok: 'ok', warn: 'warn', clip: 'clip' };
const SIZE: MeterSize = { bar: 4, gap: 2, pitch: 10, segmentGap: 2 };
const WIDTH = 600;

test('meter height stacks bars with gaps', () => {
  expect(meterHeight(0, SIZE)).toBe(0);
  expect(meterHeight(2, SIZE)).toBe(2 * SIZE.bar + SIZE.gap);
});

test('lights whole segments in hard colour zones, with the peak hold on top', () => {
  const { context, rects } = fakeCanvasContext();
  drawMeter(
    asContext(context),
    [
      { peak: -14.4, peakHold: -8, inputPeakHold: -3 },
      { peak: METER_MIN_DB, peakHold: METER_MIN_DB, inputPeakHold: METER_MIN_DB },
    ],
    colors,
    WIDTH,
    SIZE,
  );
  const height = SIZE.bar;
  const unlit = (y: number) => [
    { style: 'ok', x: 0, y, width: 400, height, alpha: 0.2 },
    { style: 'warn', x: 400, y, width: 110, height, alpha: 0.2 },
    { style: 'clip', x: 510, y, width: 90, height, alpha: 0.2 },
  ];
  const painted = rects.map((r) => ({
    ...r,
    x: Math.round(r.x),
    width: Math.round(r.width),
  }));
  const second = SIZE.bar + SIZE.gap;
  expect(painted).toHaveLength(9);
  expect(painted).toEqual(expect.arrayContaining([...unlit(0), ...unlit(second)]));
  expect(painted.filter((r) => r.alpha === 1)).toEqual([
    { style: 'ok', x: 0, y: 0, width: 400, height, alpha: 1 },
    { style: 'warn', x: 400, y: 0, width: 60, height, alpha: 1 },
    { style: 'clip', x: 518, y: 0, width: 2, height, alpha: 1 },
  ]);
  expect(context.clearRect).toHaveBeenCalledWith(8, 0, SIZE.segmentGap, meterHeight(2, SIZE));
  expect(context.clearRect).toHaveBeenCalledTimes(1 + WIDTH / SIZE.pitch);
});
