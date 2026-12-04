import { filterFields, slidersOf } from '$src/features/sources/properties/filterFields';
import { filterTypes } from '$src/features/sources/properties/filterTypes';
import { hasVideo } from '$src/features/sources/properties/hasVideo';
import { hexOf, packedOf } from '$src/shared/color/packedColor';

test('every audio filter type has its slider table', () => {
  const audio = Object.entries(filterTypes).filter(([, info]) => info.audio);
  expect(audio.every(([type]) => type in filterFields)).toBe(true);
  expect(slidersOf({ type: 'polarity' })).toEqual([]);
  expect(slidersOf({ type: 'renderDelay', ms: 0 }).map((f) => f.key)).toEqual(['ms']);
  const crop = {
    type: 'cropPad' as const,
    relative: true,
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
    width: 0,
    height: 0,
  };
  expect(slidersOf(crop).map((f) => f.label)).toEqual([
    'filters.left',
    'filters.top',
    'filters.right',
    'filters.bottom',
  ]);
  expect(slidersOf({ ...crop, relative: false }).map((f) => f.label)).toEqual([
    'filters.x',
    'filters.y',
    'filters.width',
    'filters.height',
  ]);
  expect(hasVideo({ type: 'audioInput', deviceId: '', downmix: true, channelMap: [] })).toBe(false);
  expect(hasVideo({ type: 'color', rgba: 0, width: 1920, height: 1080 })).toBe(true);
});

test('packed colours round-trip through hex', () => {
  expect(hexOf(0x00ff00ff)).toBe('#00ff00');
  expect(packedOf('#ff8000')).toBe(0xff8000ff);
});
