import { splitByOf } from '$src/features/settings/output/splitByOf';
import { SplitBy } from '$src/features/settings/output/splitOptions';

test('size wins over time and neither means no split', () => {
  expect(splitByOf({ splitMinutes: 0, splitMegabytes: 0 })).toBe(SplitBy.None);
  expect(splitByOf({ splitMinutes: 15, splitMegabytes: 0 })).toBe(SplitBy.Time);
  expect(splitByOf({ splitMinutes: 15, splitMegabytes: 512 })).toBe(SplitBy.Size);
});
