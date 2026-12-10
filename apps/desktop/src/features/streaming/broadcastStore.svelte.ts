import { operate } from '$src/shared/ipc/operate';
import type { Platform } from '$src/shared/bindings/Platform';
import type { PlatformLive } from '$src/shared/bindings/PlatformLive';

export const broadcast = $state<{
  /** Platforms that rejected the last title or category sent to them. */
  failed: Platform[];
  /** What each streamed platform last reported about the stream. */
  live: PlatformLive[];
  goingLive: boolean;
}>({ failed: [], live: [], goingLive: false });

export const liveOf = (platform: Platform) =>
  broadcast.live.find((entry) => entry.platform === platform)?.status;

export async function applyBroadcast(): Promise<void> {
  broadcast.failed = await operate('apply_broadcast', {});
}

export async function refreshLive(): Promise<void> {
  broadcast.live = await operate('live_status', {});
}

export async function beginBroadcast(): Promise<void> {
  broadcast.live = [];
  await applyBroadcast();
  await refreshLive();
}

export async function goLive(): Promise<void> {
  broadcast.goingLive = true;
  try {
    await operate('go_live_broadcast', {});
    await refreshLive();
  } finally {
    broadcast.goingLive = false;
  }
}
