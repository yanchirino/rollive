import { elapsed } from '$src/shared/time/elapsed';

test('formats elapsed time', () => {
  expect(elapsed(0, 3_723_000)).toBe('01:02:03');
  expect(elapsed(10, 0)).toBe('00:00:00');
});
