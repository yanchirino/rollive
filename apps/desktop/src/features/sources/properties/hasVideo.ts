import type { SourceKind } from '$src/shared/bindings/SourceKind';

const AUDIO_ONLY: readonly SourceKind['type'][] = [
  'audioInput',
  'audioOutput',
  'audioDeviceOutput',
];

export function hasVideo(kind: SourceKind): boolean {
  return !AUDIO_ONLY.includes(kind.type);
}
