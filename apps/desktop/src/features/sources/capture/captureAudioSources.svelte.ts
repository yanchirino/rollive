import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { SvelteSet } from 'svelte/reactivity';
import type { SourceId } from '$src/shared/bindings/SourceId';

/** Sources whose capture carries sound, such as a camera with its own audio. */
export const captureAudioSources = new SvelteSet<SourceId>();

function apply(list: readonly SourceId[]): void {
  captureAudioSources.clear();
  for (const source of list) captureAudioSources.add(source);
}

export async function watchCaptureAudioSources(): Promise<UnlistenFn> {
  apply(await operate('capture_audio_sources', {}));
  return listen<SourceId[]>(AppEvent['capture-audio'], (event) => apply(event.payload));
}
