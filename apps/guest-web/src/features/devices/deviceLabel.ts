import type { MessageKey } from '$src/shared/i18n/types';
import { DeviceKind } from './DeviceKind';

export const deviceLabel: Record<DeviceKind, MessageKey> = {
  [DeviceKind.Mic]: 'devices.mic',
  [DeviceKind.Speaker]: 'devices.speaker',
  [DeviceKind.Camera]: 'devices.camera',
};
