import type { MediaStatus } from '$src/shared/bindings/MediaStatus';
import type { PlayableKind } from './PlayableKind';
import { playbackClock } from './playbackClock';

const UNKNOWN_DURATION = '--:--';
const NO_SLIDES = { index: 0, count: 0 };

/** «01:24 / 03:10» for media, «3 / 12» for slideshows. */
export function playbackLabel(status: MediaStatus, kind: PlayableKind): string {
  if (kind === 'slideshow') {
    const { index, count } = status.slide ?? NO_SLIDES;
    return `${count > 0 ? index + 1 : 0} / ${count}`;
  }
  const duration = status.durationMs === null ? UNKNOWN_DURATION : playbackClock(status.durationMs);
  return `${playbackClock(status.positionMs)} / ${duration}`;
}
