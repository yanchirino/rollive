import type { RecordingContainer } from '$src/shared/bindings/RecordingContainer';
import type { MessageKey } from '$src/shared/i18n/types';

export const RECORDING_CONTAINERS: readonly { value: RecordingContainer; label: MessageKey }[] = [
  { value: 'mkv', label: 'container.mkv' },
  { value: 'mp4', label: 'container.mp4' },
  { value: 'mov', label: 'container.mov' },
  { value: 'hybridMp4', label: 'container.hybridMp4' },
  { value: 'hybridMov', label: 'container.hybridMov' },
  { value: 'fragmentedMp4', label: 'container.fragmentedMp4' },
  { value: 'fragmentedMov', label: 'container.fragmentedMov' },
  { value: 'mpegTs', label: 'container.mpegTs' },
  { value: 'flv', label: 'container.flv' },
];
