import { FpsMode } from '$src/features/settings/video/FpsMode';
import { fpsModeOf } from '$src/features/settings/video/fpsModeOf';
import { COMMON_FRAME_RATES } from '$tests/support/backend';

test('common fractions show as common, whole rates as integer and the rest as fraction', () => {
  expect(fpsModeOf({ num: 30000, den: 1001 }, COMMON_FRAME_RATES)).toBe(FpsMode.Common);
  expect(fpsModeOf({ num: 48, den: 1 }, COMMON_FRAME_RATES)).toBe(FpsMode.Integer);
  expect(fpsModeOf({ num: 120000, den: 1001 }, COMMON_FRAME_RATES)).toBe(FpsMode.Fraction);
});
