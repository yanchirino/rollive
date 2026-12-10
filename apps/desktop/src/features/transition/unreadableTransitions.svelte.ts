import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { TransitionId } from '$src/shared/bindings/TransitionId';

/** Stingers whose file cannot be read. */
export const unreadableTransitions = $state<{ ids: TransitionId[] }>({ ids: [] });

export function isUnreadable(id: TransitionId): boolean {
  return unreadableTransitions.ids.includes(id);
}

export async function watchUnreadableTransitions(): Promise<UnlistenFn> {
  const stop = await listen<TransitionId[]>(AppEvent['stinger-state'], (event) => {
    unreadableTransitions.ids = event.payload;
  });
  unreadableTransitions.ids = await operate('unreadable_transitions', {});
  return stop;
}
