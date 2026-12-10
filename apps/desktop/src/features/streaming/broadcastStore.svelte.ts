import { operate } from '$src/shared/ipc/operate';
import type { Platform } from '$src/shared/bindings/Platform';

/** Platforms that rejected the last title or category sent to them. */
export const broadcast = $state<{ failed: Platform[] }>({ failed: [] });

export async function applyBroadcast(): Promise<void> {
  broadcast.failed = await operate('apply_broadcast', {});
}
