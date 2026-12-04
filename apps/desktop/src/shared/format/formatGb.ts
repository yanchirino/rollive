import { MB_PER_GB } from '../units/units';
import { formatNumber } from './formatNumber';

/** `mb` megabytes expressed in gigabytes with `digits` decimals. */
export function formatGb(mb: number, digits = 0): string {
  return formatNumber(mb / MB_PER_GB, digits);
}
