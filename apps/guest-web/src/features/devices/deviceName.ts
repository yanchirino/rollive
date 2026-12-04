import { t } from '$src/shared/i18n/translator';
import type { DeviceKind } from './DeviceKind';
import { deviceLabel } from './deviceLabel';

/** Browsers hide labels until media is allowed, so unnamed devices get a numbered one. */
export function deviceName(device: MediaDeviceInfo, kind: DeviceKind, index: number): string {
  return device.label || `${t(deviceLabel[kind])} ${index + 1}`;
}
