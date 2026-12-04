/** Forwards pushed values at a bounded rate; the latest value pending always lands. */
export interface Throttler<T> {
  push(value: T): void;
  cancel(): void;
}
