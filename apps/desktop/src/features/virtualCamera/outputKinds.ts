import type { MessageKey } from '$src/shared/i18n/types';
import { VirtualCameraOutputKind } from './VirtualCameraOutputKind';

export const OUTPUT_KINDS: readonly { value: VirtualCameraOutputKind; label: MessageKey }[] = [
  { value: VirtualCameraOutputKind.Program, label: 'virtualCamera.program' },
  { value: VirtualCameraOutputKind.Preview, label: 'virtualCamera.preview' },
  { value: VirtualCameraOutputKind.Scene, label: 'virtualCamera.scene' },
  { value: VirtualCameraOutputKind.Source, label: 'virtualCamera.source' },
];
