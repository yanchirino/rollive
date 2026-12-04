import { throttle } from '$src/shared/time/throttle';
import { ThrottledValue } from '$src/shared/time/ThrottledValue.svelte';

const INTERVAL = 100;

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test('applies the first value at once and only the latest per interval', () => {
  const applied: number[] = [];
  const rate = throttle((value: number) => applied.push(value), INTERVAL);
  rate.push(1);
  rate.push(2);
  rate.push(3);
  expect(applied).toEqual([1]);
  vi.advanceTimersByTime(INTERVAL);
  expect(applied).toEqual([1, 3]);
  vi.advanceTimersByTime(INTERVAL);
  rate.push(4);
  expect(applied).toEqual([1, 3, 4]);
});

test('cancel drops the pending value', () => {
  const applied: number[] = [];
  const rate = throttle((value: number) => applied.push(value), INTERVAL);
  rate.push(1);
  rate.push(2);
  rate.cancel();
  vi.advanceTimersByTime(INTERVAL);
  expect(applied).toEqual([1]);
});

test('throttled value exposes the last applied value', () => {
  const value = new ThrottledValue(0, INTERVAL);
  value.push(5);
  value.push(6);
  expect(value.current).toBe(5);
  vi.advanceTimersByTime(INTERVAL);
  expect(value.current).toBe(6);
  value.push(7);
  value.cancel();
  vi.advanceTimersByTime(INTERVAL);
  expect(value.current).toBe(6);
});
