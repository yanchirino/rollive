import { operate } from '$src/shared/ipc/operate';
import type { BroadcastHealth } from '$src/shared/bindings/BroadcastHealth';
import type { Platform } from '$src/shared/bindings/Platform';

export const broadcast = $state<{
  /** Platforms that rejected the last title or category sent to them. */
  failed: Platform[];
  /** Whether the user already took a previewed YouTube broadcast live. */
  public: boolean;
  health: BroadcastHealth | null;
}>({ failed: [], public: false, health: null });

export async function applyBroadcast(): Promise<void> {
  broadcast.failed = await operate('apply_broadcast', {});
}

export function beginBroadcast(): Promise<void> {
  broadcast.public = false;
  broadcast.health = null;
  return applyBroadcast();
}

export async function goLive(): Promise<void> {
  await operate('go_live_broadcast', {});
  broadcast.public = true;
}

export async function refreshHealth(): Promise<void> {
  broadcast.health = await operate('youtube_health', {});
}
