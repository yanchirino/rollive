import { operate } from '$src/shared/ipc/operate';
import { t } from '$src/shared/i18n/translator.svelte';
import type { DeviceOption } from './DeviceOption';
import type { SourceTypeId } from './SourceTypeId';

const named = (list: readonly { id: string; name: string }[]): DeviceOption[] =>
  list.map((d) => ({ value: d.id, label: d.name }));

/** Capture targets a source type can pick from; empty for types without devices. */
export async function devicesFor(type: SourceTypeId): Promise<DeviceOption[]> {
  switch (type) {
    case 'appAudio':
      return applicationOptions();
    case 'camera':
      return named(await operate('list_cameras', {}));
    case 'audioInput':
      return named(await operate('list_audio_inputs', {}));
    case 'audioDeviceOutput':
      return named(await operate('list_audio_outputs', {}));
    default:
      return [];
  }
}

/** Displays by UUID, named as the system names them, or numbered when it does not. */
export async function displayOptions(): Promise<DeviceOption[]> {
  return (await operate('list_displays', {})).map((d, index) => ({
    value: d.id,
    label: d.name
      ? t('add.screenName', { name: d.name, width: d.width, height: d.height })
      : t('add.screenN', { n: index + 1, width: d.width, height: d.height }),
  }));
}

export async function windowOptions(
  showHidden: boolean,
  showEmptyNames: boolean,
): Promise<DeviceOption[]> {
  return (await operate('list_windows', { showHidden, showEmptyNames })).map((w) => ({
    value: w.id,
    label: `[${w.app}] ${w.title}`,
  }));
}

export async function applicationOptions(): Promise<DeviceOption[]> {
  return (await operate('list_applications', {})).map((a) => ({
    value: a.bundleId,
    label: a.name,
  }));
}
