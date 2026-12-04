import { DeviceKind } from './DeviceKind';
import { devices } from './devices.svelte';

export function deviceList(kind: DeviceKind): MediaDeviceInfo[] {
  switch (kind) {
    case DeviceKind.Mic:
      return devices.mics;
    case DeviceKind.Speaker:
      return devices.speakers;
    case DeviceKind.Camera:
      return devices.cameras;
  }
}

function storedId(kind: DeviceKind): string {
  switch (kind) {
    case DeviceKind.Mic:
      return devices.micId;
    case DeviceKind.Speaker:
      return devices.speakerId;
    case DeviceKind.Camera:
      return devices.cameraId;
  }
}

/** Without a stored or still-present choice the browser uses its default, listed first. */
export function chosenId(kind: DeviceKind): string {
  const list = deviceList(kind);
  const id = storedId(kind);
  return list.some((d) => d.deviceId === id) ? id : (list[0]?.deviceId ?? '');
}
