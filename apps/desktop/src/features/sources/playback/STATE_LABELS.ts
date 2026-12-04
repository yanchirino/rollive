import type { MediaState } from '$src/shared/bindings/MediaState';
import type { MessageKey } from '$src/shared/i18n/types';

export const STATE_LABELS: Record<MediaState, MessageKey> = {
  playing: 'playback.state.playing',
  paused: 'playback.state.paused',
  stopped: 'playback.state.stopped',
  ended: 'playback.state.ended',
  error: 'playback.state.error',
};
