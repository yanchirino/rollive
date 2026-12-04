import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { SvelteMap } from 'svelte/reactivity';
import type { MediaStatus } from '$src/shared/bindings/MediaStatus';
import type { SourceId } from '$src/shared/bindings/SourceId';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Where every media source and slideshow is in its playback. */
export const mediaStatuses = new SvelteMap<SourceId, MediaStatus>();

function apply(list: readonly MediaStatus[]): void {
  mediaStatuses.clear();
  for (const status of list) mediaStatuses.set(status.source, status);
}

export async function watchMediaStatuses(): Promise<UnlistenFn> {
  apply(await call(Command.MediaStatuses, {}));
  return listen<MediaStatus[]>(AppEvent['media-status'], (event) => apply(event.payload));
}

/** The status of `source`, stopped at the start until the backend reports one. */
export function statusOf(source: SourceId): MediaStatus {
  return (
    mediaStatuses.get(source) ?? {
      source,
      state: 'stopped',
      positionMs: 0,
      durationMs: null,
      slide: null,
    }
  );
}
