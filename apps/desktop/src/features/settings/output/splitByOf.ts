import type { RecordingSettings } from '$src/shared/bindings/RecordingSettings';
import { SplitBy } from './splitOptions';

/** Which automatic split the recording uses; size wins if both are set. */
export function splitByOf(recording: Pick<RecordingSettings, 'splitMinutes' | 'splitMegabytes'>) {
  if (recording.splitMegabytes > 0) return SplitBy.Size;
  return recording.splitMinutes > 0 ? SplitBy.Time : SplitBy.None;
}
