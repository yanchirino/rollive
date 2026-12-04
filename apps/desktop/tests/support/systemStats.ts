import type { SystemStats } from '$src/shared/bindings/SystemStats';

export function systemStats(overrides: Partial<SystemStats> = {}): SystemStats {
  return {
    cpuPercent: 3,
    systemCpuPercent: 40,
    ramMb: 120,
    ramUsedMb: 512,
    ramTotalMb: 1024,
    fps: 60,
    renderMs: 1.5,
    readbackMs: 0.5,
    renderedFrames: 600,
    laggedFrames: 2,
    encodedFrames: 590,
    skippedFrames: 1,
    recordingKbps: 0,
    recordingQueueMs: 0,
    slowDisk: false,
    estimateKbps: 6480,
    diskFreeBytes: 36_000_000_000,
    diskSecondsLeft: 44_444,
    ...overrides,
  };
}
