import { SECONDS_PER_HOUR } from '$src/shared/units/units';

/** Whole hours of recording left, or `null` when there is no estimate. */
export function diskHours(secondsLeft: number | null): number | null {
  return secondsLeft === null ? null : Math.floor(secondsLeft / SECONDS_PER_HOUR);
}
