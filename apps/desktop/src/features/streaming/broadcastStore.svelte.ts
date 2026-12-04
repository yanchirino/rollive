import type { Platform } from '$src/shared/bindings/Platform';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Platforms that rejected the last title or category sent to them. */
export const broadcast = $state<{ failed: Platform[] }>({ failed: [] });

export async function applyBroadcast(): Promise<void> {
  broadcast.failed = await call(Command.ApplyBroadcast, {});
}
