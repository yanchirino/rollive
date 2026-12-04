import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

let available: Promise<boolean> | null = null;

/** Whether this build can render web pages; it never changes while the app runs. */
export function browserAvailable(): Promise<boolean> {
  available ??= call(Command.BrowserAvailable, {}).catch(() => false);
  return available;
}
