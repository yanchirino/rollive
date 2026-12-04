import { MS_PER_SECOND } from '$src/shared/units/units';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { pushSample } from './history';
import type { SystemStats } from '$src/shared/bindings/SystemStats';

const POLL_MS = MS_PER_SECOND;

export const stats = $state<SystemStats>({
  cpuPercent: 0,
  systemCpuPercent: 0,
  ramMb: 0,
  ramUsedMb: 0,
  ramTotalMb: 0,
  fps: 0,
  renderMs: 0,
  readbackMs: 0,
  renderedFrames: 0,
  laggedFrames: 0,
  encodedFrames: 0,
  skippedFrames: 0,
  recordingKbps: 0,
  recordingQueueMs: 0,
  slowDisk: false,
  estimateKbps: 0,
  diskFreeBytes: 0,
  diskSecondsLeft: null,
});

/** The numbers the stats window charts, the only ones that keep a history. */
type HistoryKey =
  'fps' | 'cpuPercent' | 'ramMb' | 'skippedFrames' | 'laggedFrames' | 'diskFreeBytes';

export const statsHistory = $state<Record<HistoryKey, number[]>>({
  fps: [],
  cpuPercent: [],
  ramMb: [],
  skippedFrames: [],
  laggedFrames: [],
  diskFreeBytes: [],
});

export async function sampleStats(): Promise<void> {
  const sample = await call(Command.SystemStats, {});
  Object.assign(stats, sample);
  for (const key of Object.keys(statsHistory) as HistoryKey[]) {
    statsHistory[key] = pushSample(statsHistory[key], sample[key]);
  }
}

let watchers = 0;
let timer: ReturnType<typeof setInterval> | undefined;

function poll(): void {
  if (!document.hidden) void sampleStats();
}

/** Polls while at least one view showing the stats is open; returns the function that leaves. */
export function watchStats(): () => void {
  watchers += 1;
  if (watchers === 1) {
    poll();
    timer = setInterval(poll, POLL_MS);
  }
  let left = false;
  return () => {
    if (left) return;
    left = true;
    watchers -= 1;
    if (watchers === 0) clearInterval(timer);
  };
}
