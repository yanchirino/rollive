import { operate } from '$src/shared/ipc/operate';
import type { MonitorId } from '$src/shared/bindings/MonitorId';

/** Displays a projector can go full screen on, as last listed. */
export const projectorMonitors = $state<{ list: MonitorId[] }>({ list: [] });

export async function loadMonitors(): Promise<void> {
  projectorMonitors.list = await operate('list_monitors', {});
}
