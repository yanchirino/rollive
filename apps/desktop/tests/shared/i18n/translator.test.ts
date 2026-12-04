import { locale, setLocale, t } from '$src/shared/i18n/translator.svelte';
import { es } from '$src/shared/i18n/es';
import { en } from '$src/shared/i18n/en';

test('dictionaries share keys', () => {
  expect(Object.keys(en).sort()).toEqual(Object.keys(es).sort());
});

test('switches locale and interpolates', () => {
  setLocale('en');
  expect(locale()).toBe('en');
  expect(t('common.close')).toBe('Close');
  setLocale('es');
  expect(locale()).toBe('es');
});
