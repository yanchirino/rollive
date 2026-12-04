import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { bitrateKbps } from './bitrate';
import { applyBroadcast } from './broadcastStore.svelte';
import type { StreamingStatus } from '$src/shared/bindings/StreamingStatus';

export const streaming = $state<StreamingStatus>({
  active: false,
  startedAt: null,
  links: [],
  fallback: false,
});

/** Current kbit/s per destination id, derived from consecutive status events. */
export const bitrates = $state<Record<string, number>>({});
let previous = { at: 0, bytes: new Map<string, number>() };

function apply(status: StreamingStatus): void {
  const at = Date.now();
  for (const link of status.links) {
    const before = previous.bytes.get(link.id);
    if (before !== undefined)
      bitrates[link.id] = bitrateKbps(before, link.bytesSent, at - previous.at);
  }
  previous = { at, bytes: new Map(status.links.map((l) => [l.id, l.bytesSent])) };
  Object.assign(streaming, status);
}

export async function startStreaming(): Promise<void> {
  apply(await call(Command.StartStreaming, {}));
  void applyBroadcast();
}

export async function stopStreaming(): Promise<void> {
  apply(await call(Command.StopStreaming, {}));
}

export function linkOf(id: string) {
  return streaming.links.find((link) => link.id === id);
}

/** Loads the current status and follows backend changes; returns the unsubscribe function. */
export async function watchStreaming(): Promise<() => void> {
  apply(await call(Command.StreamingStatus, {}));
  return listen<StreamingStatus>(AppEvent['streaming-status'], (event) => apply(event.payload));
}
