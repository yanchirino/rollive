import { operate } from '$src/shared/ipc/operate';

let available: Promise<boolean> | null = null;

/** Whether this build can render web pages; it never changes while the app runs. */
export function browserAvailable(): Promise<boolean> {
  available ??= operate('browser_available', {}).catch(() => false);
  return available;
}
