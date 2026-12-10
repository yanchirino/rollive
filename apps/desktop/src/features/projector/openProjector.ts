import { operate } from '$src/shared/ipc/operate';
import type { MonitorId } from '$src/shared/bindings/MonitorId';
import type { ProjectorKind } from '$src/shared/bindings/ProjectorKind';

/** Full screen on `monitor`, or in a window where the backend places new projectors. */
export function openProjector(kind: ProjectorKind, monitor: MonitorId | null): Promise<string> {
  return operate('open_projector', { kind, monitor, window: null });
}
