import { MS_PER_SECOND, SECONDS_PER_HOUR, SECONDS_PER_MINUTE } from '$src/shared/units/units';

/** `hh:mm:ss` between two Unix-millisecond instants. */
export function elapsed(from: number, to: number): string {
  const total = Math.max(0, Math.floor((to - from) / MS_PER_SECOND));
  const hours = Math.floor(total / SECONDS_PER_HOUR);
  const minutes = Math.floor((total % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
  const seconds = total % SECONDS_PER_MINUTE;
  return [hours, minutes, seconds].map((v) => String(v).padStart(2, '0')).join(':');
}
