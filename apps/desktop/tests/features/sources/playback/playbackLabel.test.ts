import { playbackClock } from '$src/features/sources/playback/playbackClock';
import { playbackLabel } from '$src/features/sources/playback/playbackLabel';
import type { MediaStatus } from '$src/shared/bindings/MediaStatus';

const status = (overrides: Partial<MediaStatus>): MediaStatus => ({
  source: 'clip',
  state: 'playing',
  positionMs: 0,
  durationMs: null,
  slide: null,
  ...overrides,
});

test('clocks read minutes and seconds, with hours only when needed', () => {
  expect(playbackClock(84_900)).toBe('01:24');
  expect(playbackClock(3_725_000)).toBe('1:02:05');
  expect(playbackClock(-5)).toBe('00:00');
});

test('media shows position over duration and slideshows their slide', () => {
  expect(playbackLabel(status({ positionMs: 84_000, durationMs: 190_000 }), 'media')).toBe(
    '01:24 / 03:10',
  );
  expect(playbackLabel(status({ positionMs: 1000 }), 'media')).toBe('00:01 / --:--');
  expect(playbackLabel(status({ slide: { index: 2, count: 12 } }), 'slideshow')).toBe('3 / 12');
  expect(playbackLabel(status({}), 'slideshow')).toBe('0 / 0');
});
