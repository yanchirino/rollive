import { diskHours } from '$src/features/stats/diskHours';

test('disk time left rounds down to whole hours', () => {
  expect(diskHours(7199)).toBe(1);
  expect(diskHours(null)).toBeNull();
});
