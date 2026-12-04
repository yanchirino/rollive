import { formatNumber } from '$src/shared/format/formatNumber';
import { t } from '$src/shared/i18n/translator.svelte';
import { PERCENT } from '$src/shared/units/units';
import type { UpdateProgress } from '$src/shared/bindings/UpdateProgress';

const BYTES_PER_MB = 1_000_000;
const MB_DIGITS = 1;

/** Whole percent downloaded; 0 while the size is unknown. */
export function percentOf(progress: UpdateProgress): number {
  if (!progress.total) return 0;
  return Math.min(PERCENT, Math.floor((progress.downloaded / progress.total) * PERCENT));
}

/** `38,2 / 61,6 MB` in the current locale; just the downloaded part when the size is unknown. */
export function megabytes(progress: UpdateProgress): string {
  const mb = (bytes: number) => formatNumber(bytes / BYTES_PER_MB, MB_DIGITS);
  const done = mb(progress.downloaded);
  const shown = progress.total ? `${done} / ${mb(progress.total)}` : done;
  return `${shown} ${t('units.mb')}`;
}
