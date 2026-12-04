import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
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
      return named(await call(Command.ListCameras, {}));
    case 'audioInput':
      return named(await call(Command.ListAudioInputs, {}));
    case 'audioDeviceOutput':
      return named(await call(Command.ListAudioOutputs, {}));
    default:
      return [];
  }
}

/** Displays by UUID, named as the system names them, or numbered when it does not. */
export async function displayOptions(): Promise<DeviceOption[]> {
  return (await call(Command.ListDisplays, {})).map((d, index) => ({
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
  return (await call(Command.ListWindows, { showHidden, showEmptyNames })).map((w) => ({
    value: w.id,
    label: `[${w.app}] ${w.title}`,
  }));
}

export async function applicationOptions(): Promise<DeviceOption[]> {
  return (await call(Command.ListApplications, {})).map((a) => ({
    value: a.bundleId,
    label: a.name,
  }));
}
