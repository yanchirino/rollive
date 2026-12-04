import type { MonitorId } from '$src/shared/bindings/MonitorId';
import type { ProjectorKind } from '$src/shared/bindings/ProjectorKind';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Full screen on `monitor`, or in a window where the backend places new projectors. */
export function openProjector(kind: ProjectorKind, monitor: MonitorId | null): Promise<string> {
  return call(Command.OpenProjector, { kind, monitor, window: null });
}
