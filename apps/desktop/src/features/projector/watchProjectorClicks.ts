import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

const CLICK = 'click';
const DOUBLE_CLICK = 'dblclick';

/** Sends a projector window's clicks to the backend, which knows what each spot shows. */
export function watchProjectorClicks(target: Window): void {
  const send = (double: boolean) => (event: MouseEvent) => {
    void call(Command.ProjectorClick, { x: event.clientX, y: event.clientY, double });
  };
  target.addEventListener(CLICK, send(false));
  target.addEventListener(DOUBLE_CLICK, send(true));
}
