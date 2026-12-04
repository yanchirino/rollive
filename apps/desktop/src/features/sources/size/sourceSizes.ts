import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { SvelteMap } from 'svelte/reactivity';
import type { SourceId } from '$src/shared/bindings/SourceId';
import type { SourceSize } from '$src/shared/bindings/SourceSize';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { resolveLegacy } from './resolveLegacy';
import type { Size } from '../../transform/Size';

/** Pixel size of every source that has delivered a frame. */
export const sourceSizes = new SvelteMap<SourceId, Size>();

async function apply(list: readonly SourceSize[]): Promise<void> {
  sourceSizes.clear();
  for (const { source, width, height } of list) sourceSizes.set(source, { width, height });
  await resolveLegacy(list);
}

export async function watchSourceSizes(): Promise<UnlistenFn> {
  await apply(await call(Command.SourceSizes, {}));
  return listen<SourceSize[]>(AppEvent['source-sizes'], (event) => void apply(event.payload));
}
