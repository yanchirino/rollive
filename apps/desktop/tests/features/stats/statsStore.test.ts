import { HISTORY_LENGTH, pushSample } from '$src/features/stats/history';
import { recordingHours } from '$src/features/stats/recordingHours';
import { stats, statsHistory, watchStats } from '$src/features/stats/statsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { systemStats } from '$tests/support/systemStats';

const sample = (cpuPercent: number) => systemStats({ cpuPercent });

test('polls system stats until stopped and keeps their history', async () => {
  vi.useFakeTimers();
  let cpu = 0;
  const { calls } = fakeBackend({ [Command.SystemStats]: () => sample(++cpu) });
  const stop = watchStats();
  await vi.advanceTimersByTimeAsync(2000);
  stop();
  await vi.advanceTimersByTimeAsync(2000);
  expect(calls).toHaveLength(3);
  expect(stats).toEqual(sample(3));
  expect(statsHistory.cpuPercent).toEqual([1, 2, 3]);
  vi.useRealTimers();
});

test('history keeps only the latest samples', () => {
  const full = Array.from({ length: HISTORY_LENGTH }, (_, i) => i);
  const next = pushSample(full, 99);
  expect(next).toHaveLength(HISTORY_LENGTH);
  expect(next.at(-1)).toBe(99);
  expect(next[0]).toBe(1);
});

test('recording hours follow free space and bitrate', () => {
  expect(recordingHours(54_000_000_000, 12_000)).toBe(10);
  expect(recordingHours(1, 0)).toBe(0);
});

test('polls while any stats view is open and skips a hidden window', async () => {
  vi.useFakeTimers();
  const { calls } = fakeBackend({ [Command.SystemStats]: () => sample(1) });
  const header = watchStats();
  const window = watchStats();
  expect(calls).toHaveLength(1);
  header();
  header();
  await vi.advanceTimersByTimeAsync(1000);
  expect(calls).toHaveLength(2);
  const hidden = vi.spyOn(document, 'hidden', 'get').mockReturnValue(true);
  await vi.advanceTimersByTimeAsync(1000);
  expect(calls).toHaveLength(2);
  hidden.mockRestore();
  window();
  await vi.advanceTimersByTimeAsync(2000);
  expect(calls).toHaveLength(2);
  vi.useRealTimers();
});
