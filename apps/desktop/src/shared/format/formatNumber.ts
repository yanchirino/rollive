import { locale } from '../i18n/translator.svelte';

/** `value` with exactly `digits` decimals in the current locale. */
export function formatNumber(value: number, digits = 0): string {
  return new Intl.NumberFormat(locale(), {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(value);
}
