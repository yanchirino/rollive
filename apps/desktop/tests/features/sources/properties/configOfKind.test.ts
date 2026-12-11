import { buildKind } from '$src/features/sources/add/buildKind';
import { typeOfKind } from '$src/features/sources/add/typeOfKind';
import { configOfKind } from '$src/features/sources/properties/configOfKind';
import type { SourceKind } from '$src/shared/bindings/SourceKind';
import {
  BROWSER_DEFAULTS,
  CHAT_OVERLAY_DEFAULTS,
  FEATURED_DEFAULTS,
  IMAGE_DEFAULTS,
  MEDIA_DEFAULTS,
  SLIDESHOW_DEFAULTS,
  TEXT_DEFAULTS,
} from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';

const kinds: SourceKind[] = [
  { type: 'color', rgba: 1, width: 1920, height: 1080 },
  { type: 'image', ...IMAGE_DEFAULTS, path: '/a.png', unloadWhenHidden: true },
  {
    type: 'text',
    ...TEXT_DEFAULTS,
    input: { type: 'manual', text: 'Hola' },
    font: { face: 'Arial', style: 'Bold', size: 40 },
    color1: 2,
    color2: 2,
  },
  {
    type: 'text',
    ...TEXT_DEFAULTS,
    input: { type: 'file', path: '/chat.txt' },
    color1: 2,
    color2: 3,
    logMode: true,
  },
  { type: 'display', displayId: '1', showCursor: true, hideRollive: true },
  { type: 'window', windowId: '2', showCursor: true, showHidden: false, showEmptyNames: false },
  { type: 'camera', deviceId: '4', format: { type: 'preset', preset: 'high' }, buffering: true },
  { type: 'audioInput', deviceId: '5', downmix: true, channelMap: [] },
  { type: 'audioOutput', app: null },
  { type: 'audioOutput', app: 'Spotify' },
  { type: 'media', ...MEDIA_DEFAULTS, input: { type: 'localFile', path: '/v.mp4' } },
  {
    type: 'media',
    ...MEDIA_DEFAULTS,
    input: {
      type: 'network',
      url: 'rtmp://x',
      format: '',
      bufferingMb: 2,
      reconnectDelaySec: 10,
      seekable: false,
      ffmpegOptions: '',
    },
  },
  { type: 'slideshow', ...SLIDESHOW_DEFAULTS, files: ['/1.png'], slideTimeMs: 3000 },
  { type: 'browser', ...BROWSER_DEFAULTS, input: { type: 'url', url: 'https://x.y' } },
  { type: 'browser', ...BROWSER_DEFAULTS, input: { type: 'localFile', path: '/p.html' } },
  { type: 'scene', scene: 's2' },
  { type: 'remoteGuest', slot: 1, followsGuest: true },
  { type: 'chat', ...CHAT_OVERLAY_DEFAULTS, platforms: ['kick'], maxLines: 3 },
  { type: 'featuredMessage', ...FEATURED_DEFAULTS, style: 'minimal' },
];

test('every kind survives a round trip through the form', () => {
  for (const kind of kinds) {
    expect(buildKind(typeOfKind(kind), configOfKind(kind))).toEqual(kind);
  }
});

test('game captures reopen as window captures', () => {
  const game: SourceKind = { type: 'game', windowId: '3' };
  expect(buildKind(typeOfKind(game), configOfKind(game))).toMatchObject({
    type: 'window',
    windowId: '3',
  });
});
