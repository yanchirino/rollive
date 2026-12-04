import type { RecordingQuality } from '$src/shared/bindings/RecordingQuality';
import type { MessageKey } from '$src/shared/i18n/types';

export const RECORDING_QUALITIES: readonly { value: RecordingQuality; label: MessageKey }[] = [
  { value: 'sameAsStream', label: 'recording.sameAsStream' },
  { value: 'own', label: 'recording.own' },
];
