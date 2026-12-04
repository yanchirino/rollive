import { createSubscriber } from 'svelte/reactivity';
import { MS_PER_SECOND } from '../units/units';

const subscribe = createSubscriber((update) => {
  const timer = setInterval(update, MS_PER_SECOND);
  return () => clearInterval(timer);
});

/** Unix-millisecond time; reactive readers rerun every second, sharing one timer. */
export function now(): number {
  subscribe();
  return Date.now();
}
