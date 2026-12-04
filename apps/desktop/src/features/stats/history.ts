/** How many one-second samples the sparklines keep. */
export const HISTORY_LENGTH = 60;

/** `series` with `value` appended, trimmed to the last {@link HISTORY_LENGTH} samples. */
export function pushSample(series: readonly number[], value: number): number[] {
  return [...series, value].slice(-HISTORY_LENGTH);
}
