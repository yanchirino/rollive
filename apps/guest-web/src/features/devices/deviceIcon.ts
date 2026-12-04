import { Mic, Video, Volume2, type LucideIcon } from '@lucide/svelte';
import { DeviceKind } from './DeviceKind';

export const deviceIcon: Record<DeviceKind, LucideIcon> = {
  [DeviceKind.Mic]: Mic,
  [DeviceKind.Speaker]: Volume2,
  [DeviceKind.Camera]: Video,
};
