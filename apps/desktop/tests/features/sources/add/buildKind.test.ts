import { DEFAULT_CONFIG } from '$src/features/sources/add/SourceConfig';
import type { SourceTypeId } from '$src/features/sources/add/SourceTypeId';
import { buildKind } from '$src/features/sources/add/buildKind';
import { isComplete } from '$src/features/sources/add/isComplete';
import { typeOfKind } from '$src/features/sources/add/typeOfKind';
import { hexOf, packedOf } from '$src/shared/color/packedColor';
import { sourceTypes } from '$src/features/sources/add/sourceTypes';

const config = {
  ...DEFAULT_CONFIG,
  slideshow: { ...DEFAULT_CONFIG.slideshow, files: ['/a.png'] },
  image: { ...DEFAULT_CONFIG.image, path: '/a.png' },
  media: { ...DEFAULT_CONFIG.media, input: { type: 'localFile' as const, path: '/a.mp4' } },
  textSource: { ...DEFAULT_CONFIG.textSource, input: { type: 'manual' as const, text: 'Hola' } },
  browser: { ...DEFAULT_CONFIG.browser, input: { type: 'url' as const, url: 'https://x.dev' } },
  deviceId: 'd',
  scene: 's2',
  app: 'Safari',
};

test('every grid type builds a kind that maps back to it', () => {
  for (const { id } of sourceTypes) {
    const kind = buildKind(id, {
      ...config,
      captureMethod: id === 'window' ? 'window' : 'display',
    });
    expect(typeOfKind(kind)).toBe(id);
    expect(isComplete(id, config)).toBe(true);
  }
});

test('incomplete configs are rejected per type', () => {
  const empty = {
    ...DEFAULT_CONFIG,
    browser: { ...DEFAULT_CONFIG.browser, input: { type: 'url' as const, url: 'nope' } },
  };
  expect(isComplete('window', { ...empty, captureMethod: 'window' })).toBe(false);
  expect(isComplete('display', { ...empty, captureMethod: 'application' })).toBe(false);
  const needs: SourceTypeId[] = [
    'appAudio',
    'image',
    'media',
    'slideshow',
    'text',
    'browser',
    'scene',
  ];
  for (const id of needs) expect(isComplete(id, empty)).toBe(false);
  for (const id of [
    'display',
    'camera',
    'audioInput',
    'audioOutput',
    'color',
    'remoteGuest',
  ] as const) {
    expect(isComplete(id, empty)).toBe(true);
  }
});

test('hex colours round-trip as opaque rgba', () => {
  expect(hexOf(0x00aeffff)).toBe('#00aeff');
  expect(packedOf('#00aeff')).toBe(0x00aeffff);
});
