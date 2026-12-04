import type { AudioOptions } from '$src/shared/bindings/AudioOptions';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import type { RecordingSettings } from '$src/shared/bindings/RecordingSettings';
import type { StreamSettings } from '$src/shared/bindings/StreamSettings';
import type { VideoSettings } from '$src/shared/bindings/VideoSettings';
import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';

/** Everything the Settings window edits before Apply. */
export interface SettingsDraft {
  prefs: AppPrefs;
  video: VideoSettings;
  recording: RecordingSettings;
  stream: StreamSettings;
  audio: AudioOptions;
  virtualCamera: VirtualCameraOutput;
  tunnelToken: string;
  remotePassword: string;
}
