import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

/** Whether a scene transition is running; a take is ignored until it ends. */
export const transitionState = $state({ running: false });

export function watchTransitionState(): Promise<UnlistenFn> {
  return listen<boolean>(AppEvent['transition-state'], (event) => {
    transitionState.running = event.payload;
  });
}
