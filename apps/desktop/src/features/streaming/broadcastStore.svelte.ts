import { operate } from '$src/shared/ipc/operate';
import type { BroadcastFailure } from '$src/shared/bindings/BroadcastFailure';
import type { Platform } from '$src/shared/bindings/Platform';
import type { PlatformLive } from '$src/shared/bindings/PlatformLive';
import type { ThumbnailOutcome } from '$src/shared/bindings/ThumbnailOutcome';

export const broadcast = $state<{
  /** Platforms that rejected the last title, category or start, and why. */
  failed: BroadcastFailure[];
  /** What each streamed platform last reported about the stream. */
  live: PlatformLive[];
  goingLive: boolean;
  thumbnail: ThumbnailOutcome | null;
}>({ failed: [], live: [], goingLive: false, thumbnail: null });

export const failureOf = (platform: Platform) =>
  broadcast.failed.find((failure) => failure.platform === platform);

export const liveOf = (platform: Platform) =>
  broadcast.live.find((entry) => entry.platform === platform)?.status;

export async function applyBroadcast(): Promise<void> {
  broadcast.failed = await operate('apply_broadcast', {});
}

export async function refreshLive(): Promise<void> {
  broadcast.live = await operate('live_status', {});
}

export async function sendThumbnail(): Promise<void> {
  broadcast.thumbnail = await operate('send_thumbnail', {});
}

export async function beginBroadcast(): Promise<void> {
  broadcast.live = [];
  broadcast.thumbnail = null;
  await applyBroadcast();
  await sendThumbnail().catch(() => undefined);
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
