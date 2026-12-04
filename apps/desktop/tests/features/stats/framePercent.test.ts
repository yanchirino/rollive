import { framePercent } from '$src/features/stats/framePercent';

test('frame shares are percentages of their total', () => {
  expect(framePercent(152, 151_200)).toBeCloseTo(0.1005, 3);
  expect(framePercent(3, 0)).toBe(0);
});
