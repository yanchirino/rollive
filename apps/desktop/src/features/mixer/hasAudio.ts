import type { SourceKind } from '$src/shared/bindings/SourceKind';
import type { SourceId } from '$src/shared/bindings/SourceId';
import { captureAudioSources } from '../sources/capture/captureAudioSources.svelte';

const AUDIO_KINDS: readonly SourceKind['type'][] = [
  'audioInput',
  'audioOutput',
  'audioDeviceOutput',
  'media',
  'remoteGuest',
  'browser',
  'display',
  'window',
  'application',
];

/** Screen, window and application captures always carry sound; a camera only when it has some. */
export function hasAudio(kind: SourceKind, source?: SourceId): boolean {
  if (kind.type === 'camera') return source !== undefined && captureAudioSources.has(source);
  return AUDIO_KINDS.includes(kind.type);
}
