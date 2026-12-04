import type { SourceHotkey } from '$src/shared/bindings/SourceHotkey';
import type { SourceKind } from '$src/shared/bindings/SourceKind';

const AUDIO: readonly SourceHotkey[] = ['mute', 'unmute', 'pushToMute', 'pushToTalk'];

/** Hotkeys each kind of source offers, unset until recorded. */
export const SOURCE_HOTKEYS: Partial<Record<SourceKind['type'], readonly SourceHotkey[]>> = {
  audioInput: AUDIO,
  audioDeviceOutput: AUDIO,
  audioOutput: AUDIO,
  media: [...AUDIO, 'mediaRestart', 'mediaPlay', 'mediaPause', 'mediaStop'],
  slideshow: ['mediaPlayPause', 'mediaRestart', 'mediaStop', 'slideNext', 'slidePrevious'],
};
