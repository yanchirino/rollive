import { scaleOf, zoneOf } from '$src/features/mixer/meterScale';

test('meter scale and zones', () => {
  expect(scaleOf(-60)).toBe(0);
  expect(scaleOf(6)).toBe(1);
  expect(scaleOf(100)).toBe(1);
  expect([zoneOf(-30), zoneOf(-15), zoneOf(-3)]).toEqual(['ok', 'warn', 'clip']);
});
