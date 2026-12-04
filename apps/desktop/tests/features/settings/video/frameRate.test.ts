import { frameRate } from '$src/features/settings/video/frameRate';

test('fractions read as frames per second to two decimals', () => {
  expect(frameRate({ num: 30_000, den: 1001 })).toBe(29.97);
  expect(frameRate({ num: 60, den: 1 })).toBe(60);
  expect(frameRate({ num: 25, den: 0 })).toBe(25);
});
