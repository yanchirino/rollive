import { MS_PER_SECOND, SECONDS_PER_HOUR, SECONDS_PER_MINUTE } from '$src/shared/units/units';

const pad = (value: number) => String(value).padStart(2, '0');

/** `mm:ss`, or `h:mm:ss` from an hour on, of a playback position. */
export function playbackClock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / MS_PER_SECOND));
  const hours = Math.floor(total / SECONDS_PER_HOUR);
  const minutes = Math.floor((total % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
  const clock = `${pad(minutes)}:${pad(total % SECONDS_PER_MINUTE)}`;
  return hours > 0 ? `${hours}:${clock}` : clock;
}
