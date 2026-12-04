import { startOfDay } from './startOfDay';

const DAY_MS = 24 * 60 * 60 * 1000;

export function dayLabel(
  day: number,
  words: { today: string; yesterday: string },
  locale: string,
  now: number = Date.now(),
): string {
  const today = startOfDay(now);
  if (day === today) return words.today;
  // Rounded, because a daylight-saving change makes one day 23 or 25 hours long.
  if (Math.round((today - day) / DAY_MS) === 1) return words.yesterday;
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long' }).format(day);
}
