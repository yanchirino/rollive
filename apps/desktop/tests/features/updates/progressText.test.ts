import { megabytes, percentOf } from '$src/features/updates/progressText';
import { setLocale } from '$src/shared/i18n/translator.svelte';

test('progress reads as a whole percent and megabytes in the locale', () => {
  const progress = { downloaded: 38_200_000, total: 61_600_000 };
  expect(percentOf(progress)).toBe(62);
  expect(megabytes(progress)).toBe('38,2 / 61,6 MB');
  setLocale('en');
  expect(megabytes(progress)).toBe('38.2 / 61.6 MB');
  expect(percentOf({ downloaded: 5, total: null })).toBe(0);
  expect(megabytes({ downloaded: 1_500_000, total: null })).toBe('1.5 MB');
  expect(percentOf({ downloaded: 10, total: 5 })).toBe(100);
  setLocale('es');
});
