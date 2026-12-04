import type { MonitorId } from '$src/shared/bindings/MonitorId';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Displays a projector can go full screen on, as last listed. */
export const projectorMonitors = $state<{ list: MonitorId[] }>({ list: [] });

export async function loadMonitors(): Promise<void> {
  projectorMonitors.list = await call(Command.ListMonitors, {});
}
