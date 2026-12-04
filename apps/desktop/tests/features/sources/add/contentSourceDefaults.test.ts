import { DEFAULT_CONFIG } from '$src/features/sources/add/SourceConfig';
import { buildKind } from '$src/features/sources/add/buildKind';
import { isComplete } from '$src/features/sources/add/isComplete';
import { CONTENT_SOURCE_RANGES } from '$src/features/sources/add/CONTENT_SOURCE_RANGES';
import { NETWORK_INPUT_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';

const config = () => structuredClone(DEFAULT_CONFIG);

test('new content sources start from the reference defaults', () => {
  const c = config();
  expect(c.media).toMatchObject({ looped: false, restartOnActivate: true, clearOnMediaEnd: true });
  expect(c.media.speedPercent).toBe(100);
  expect(c.slideshow).toMatchObject({
    transition: 'fade',
    slideTimeMs: 2000,
    transitionMs: 700,
    width: 1920,
    height: 1080,
    mode: 'auto',
    playback: 'loop',
    behavior: 'alwaysPlay',
  });
  expect(c.browser).toMatchObject({ width: 800, height: 600, fps: 30 });
  expect(c.browser.css).toContain('rgba(0, 0, 0, 0)');
  expect(c.textSource.font.size).toBe(256);
  expect(c.textSource.font.face).toBe('');
  expect(c.textSource).toMatchObject({ logLines: 6, antialiasing: true });
  expect(c.width).toBe(1920);
  expect(c.browser.width).not.toBe(c.width);
});

test('ranges match what the backend keeps', () => {
  expect(CONTENT_SOURCE_RANGES.speedPercent).toEqual({ min: 1, max: 200 });
  expect(CONTENT_SOURCE_RANGES.bufferingMb).toEqual({ min: 0, max: 16 });
  expect(CONTENT_SOURCE_RANGES.reconnectDelaySec).toEqual({ min: 1, max: 60 });
  expect(CONTENT_SOURCE_RANGES.slideTimeMs).toEqual({ min: 50, max: 3_600_000 });
  expect(CONTENT_SOURCE_RANGES.transitionMs).toEqual({ min: 0, max: 3_600_000 });
  expect(CONTENT_SOURCE_RANGES.customWidth).toEqual({ min: 0, max: 4096 });
  expect(CONTENT_SOURCE_RANGES.logLines).toEqual({ min: 1, max: 1000 });
});

test('inputs that are not a typed file or URL keep their own settings', () => {
  const c = config();
  c.media.input = {
    type: 'network',
    url: 'srt://x',
    format: '',
    bufferingMb: 2,
    reconnectDelaySec: 10,
    seekable: false,
    ffmpegOptions: '',
  };
  expect(buildKind('media', c)).toMatchObject({ input: { type: 'network', url: 'srt://x' } });
  expect(isComplete('media', c)).toBe(true);
  c.textSource.input = { type: 'file', path: '/chat.txt' };
  expect(buildKind('text', c)).toMatchObject({ input: { type: 'file', path: '/chat.txt' } });
  expect(isComplete('text', c)).toBe(true);
  c.browser.input = { type: 'localFile', path: '/p.html' };
  expect(buildKind('browser', c)).toMatchObject({ input: { type: 'localFile', path: '/p.html' } });
  expect(isComplete('browser', c)).toBe(true);
  c.textSource.color1 = 7;
  c.textSource.color2 = 9;
  expect(buildKind('text', c)).toMatchObject({ color1: 7, color2: 9 });
  c.media.input = { ...NETWORK_INPUT_DEFAULTS, url: ' ' };
  expect(isComplete('media', c)).toBe(false);
});
