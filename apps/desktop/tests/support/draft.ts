import type { SettingsDraft } from '$src/features/settings/SettingsDraft';
import type { Setup } from '$src/shared/bindings/Setup';
import { DEFAULT_PREFS } from './backend';

/** The settings draft the window builds for `setup`. */
export function draftOf(setup: Setup): SettingsDraft {
  return {
    prefs: DEFAULT_PREFS,
    video: setup.video,
    recording: setup.recording,
    stream: setup.stream,
    audio: setup.audio.options,
    virtualCamera: setup.virtualCamera,
    tunnelToken: '',
    remotePassword: '',
  };
}
