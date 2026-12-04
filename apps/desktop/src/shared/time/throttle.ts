import type { Throttler } from './Throttler';

/** Applies the first value at once, then at most one value per `intervalMs`, always the latest. */
export function throttle<T>(apply: (value: T) => void, intervalMs: number): Throttler<T> {
  let last = Number.NEGATIVE_INFINITY;
  let pending: { value: T } | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const run = (value: T) => {
    last = Date.now();
    apply(value);
  };
  const flush = () => {
    timer = undefined;
    if (pending) run(pending.value);
    pending = undefined;
  };

  return {
    push(value) {
      const wait = last + intervalMs - Date.now();
      if (wait <= 0 && !timer) return run(value);
      pending = { value };
      timer ??= setTimeout(flush, wait);
    },
    cancel() {
      clearTimeout(timer);
      timer = undefined;
      pending = undefined;
    },
  };
}
