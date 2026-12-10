import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { SvelteSet } from 'svelte/reactivity';
import type { SourceId } from '$src/shared/bindings/SourceId';

/** Sources whose capture the system stopped; they wait for «Reiniciar captura». */
export const stoppedCaptures = new SvelteSet<SourceId>();

function apply(list: readonly SourceId[]): void {
  stoppedCaptures.clear();
  for (const source of list) stoppedCaptures.add(source);
}

export async function watchStoppedCaptures(): Promise<UnlistenFn> {
  apply(await operate('stopped_captures', {}));
  return listen<SourceId[]>(AppEvent['capture-state'], (event) => apply(event.payload));
}

export async function restartCapture(source: SourceId): Promise<void> {
  await operate('restart_capture', { source });
}
