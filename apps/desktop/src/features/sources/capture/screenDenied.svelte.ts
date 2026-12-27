import { operate } from '$src/shared/ipc/operate';
import { AppEvent } from '$src/shared/bindings/AppEvent';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

/** Whether the system refuses to let Rollive record the screen. */
export const screenAccess = $state({ denied: false });

export async function watchScreenDenied(): Promise<UnlistenFn> {
  screenAccess.denied = await operate('screen_denied', {});
  return listen<boolean>(AppEvent['screen-denied'], (event) => {
    screenAccess.denied = event.payload;
  });
}
