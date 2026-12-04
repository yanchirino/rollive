import { render, screen } from '@testing-library/svelte';
import Meter from '$src/features/mixer/Meter.svelte';
import { readMeterColors } from '$src/features/mixer/readMeterColors';
import { asContext, fakeCanvasContext } from '$tests/support/fakeCanvasContext';

const WIDTH = 320;

afterEach(() => vi.restoreAllMocks());

test('colours come from the design tokens', () => {
  expect(readMeterColors(document.documentElement)).toEqual({
    track: '#1e232b',
    ok: '#2fd27a',
    warn: '#ffb020',
    clip: '#ff4757',
  });
});

test('each meter is a single canvas painted at device resolution', () => {
  const { context, rects } = fakeCanvasContext();
  vi.spyOn(HTMLCanvasElement.prototype, 'clientWidth', 'get').mockReturnValue(WIDTH);
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(asContext(context));
  const { container } = render(Meter, {
    channels: [{ peak: -6, peakHold: -6, inputPeakHold: -6 }],
  });
  const meter = screen.getByRole('meter');
  expect(container.querySelectorAll('canvas')).toHaveLength(1);
  expect(meter).toHaveAttribute('aria-valuenow', '-6');
  expect(container.querySelector('canvas')?.width).toBe(WIDTH * window.devicePixelRatio);
  expect(rects[0]).toMatchObject({ style: '#1e232b', width: WIDTH });
});

test('without channels it shows two silent bars and skips painting while unsized', () => {
  const getContext = vi.spyOn(HTMLCanvasElement.prototype, 'getContext');
  render(Meter, { channels: undefined });
  expect(screen.getByRole('meter')).toHaveAttribute('aria-valuenow', '-60');
  expect(getContext).not.toHaveBeenCalled();
});
