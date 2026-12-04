import type { HardwareRateControl } from '$src/shared/bindings/HardwareRateControl';
import type { NvencPreset } from '$src/shared/bindings/NvencPreset';
import type { SpatialAq } from '$src/shared/bindings/SpatialAq';
import type { SpeedPreset } from '$src/shared/bindings/SpeedPreset';
import type { VtRateControl } from '$src/shared/bindings/VtRateControl';
import type { MessageKey } from '$src/shared/i18n/types';

export const HARDWARE_RATE_CONTROLS: readonly HardwareRateControl[] = ['cbr', 'vbr', 'cqp'];

export const VT_RATE_CONTROLS: readonly VtRateControl[] = ['cbr', 'abr', 'crf'];

export const NVENC_PRESETS: readonly NvencPreset[] = ['p1', 'p2', 'p3', 'p4', 'p5', 'p6', 'p7'];

export const SPEED_PRESETS: readonly { value: SpeedPreset; label: MessageKey }[] = [
  { value: 'speed', label: 'encoder.speed' },
  { value: 'balanced', label: 'encoder.balanced' },
  { value: 'quality', label: 'encoder.quality' },
];

export const SPATIAL_AQ: readonly { value: SpatialAq; label: MessageKey }[] = [
  { value: 'auto', label: 'encoder.auto' },
  { value: 'enabled', label: 'encoder.enabled' },
  { value: 'disabled', label: 'encoder.disabled' },
];
