import type { Throttler } from './Throttler';
import { throttle } from './throttle';

/** Reactive value that follows pushes at most once per interval. */
export class ThrottledValue<T> {
  current: T;
  readonly #throttle: Throttler<T>;

  constructor(initial: T, intervalMs: number) {
    this.current = $state(initial);
    this.#throttle = throttle((value: T) => (this.current = value), intervalMs);
  }

  push = (value: T): void => this.#throttle.push(value);
  cancel = (): void => this.#throttle.cancel();
}
