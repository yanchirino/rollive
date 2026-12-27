import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen } from '@tauri-apps/api/event';
import { bitrateKbps } from './bitrate';
import { beginBroadcast } from './broadcastStore.svelte';
import type { StreamingStatus } from '$src/shared/bindings/StreamingStatus';

export const streaming = $state<StreamingStatus>({
  active: false,
  startedAt: null,
  links: [],
  vertical: [],
  fallback: false,
});

/** Whether a destination is receiving the vertical canvas now. */
export function streamsVertical(): boolean {
  return streaming.links.some((link) => link.vertical);
}

/** Starting or stopping takes seconds while links open and platforms answer. */
export const switching = $state({ busy: false });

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

async function switchStreaming(run: () => Promise<StreamingStatus>): Promise<void> {
  if (switching.busy) return;
  switching.busy = true;
  try {
    apply(await run());
  } finally {
    switching.busy = false;
  }
}

export async function startStreaming(): Promise<void> {
  await switchStreaming(() => operate('start_streaming', {}));
  if (streaming.active) void beginBroadcast().catch(() => undefined);
}

export async function stopStreaming(): Promise<void> {
  await switchStreaming(() => operate('stop_streaming', {}));
}

export function linkOf(id: string) {
  return streaming.links.find((link) => link.id === id);
}

/** Loads the current status and follows backend changes; returns the unsubscribe function. */
export async function watchStreaming(): Promise<() => void> {
  apply(await operate('streaming_status', {}));
  return listen<StreamingStatus>(AppEvent['streaming-status'], (event) => apply(event.payload));
}
