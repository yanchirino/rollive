import type { DateRange } from './DateRange';

/**
 * Keeps a day range valid: no bound after `today`, and `from` never after `to`. When the two
 * cross, the bound the user just edited (`edited`) wins and drags the other one with it.
 */
export function clampRange(range: DateRange, edited: keyof DateRange, today: string): DateRange {
  const cap = (day: string) => (day > today ? today : day);
  const from = cap(range.from);
  const to = cap(range.to);
  if (!from || !to || from <= to) return { from, to };
  return edited === 'from' ? { from, to: from } : { from: to, to };
}
