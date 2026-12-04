import type { SourceAudio } from '$src/shared/bindings/SourceAudio';

/** Mirrors `SourceAudio::default()` for sources without saved mixer state. */
export const DEFAULT_SOURCE_AUDIO: SourceAudio = {
  volumeDb: 0,
  muted: false,
  monitoring: 'off',
  mono: false,
  balance: 0,
  syncOffsetMs: 0,
  tracks: 0b11_1111,
  pushToTalk: { enabled: false, delayMs: 0 },
  pushToMute: { enabled: false, delayMs: 0 },
};
