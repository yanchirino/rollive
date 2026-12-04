import type { Detector } from '$src/shared/bindings/Detector';
import type { ExpanderPreset } from '$src/shared/bindings/ExpanderPreset';
import type { FilterKind } from '$src/shared/bindings/FilterKind';
import type { SuppressionMethod } from '$src/shared/bindings/SuppressionMethod';
import type { MessageKey } from '$src/shared/i18n/types';

export const detectors: readonly { value: Detector; label: MessageKey }[] = [
  { value: 'rms', label: 'filters.detector.rms' },
  { value: 'peak', label: 'filters.detector.peak' },
];

export const expanderPresets: readonly { value: ExpanderPreset; label: MessageKey }[] = [
  { value: 'expander', label: 'filters.preset.expander' },
  { value: 'gate', label: 'filters.preset.gate' },
];

export const suppressionMethods: readonly { value: SuppressionMethod; label: MessageKey }[] = [
  { value: 'speex', label: 'filters.method.speex' },
  { value: 'rnNoise', label: 'filters.method.rnNoise' },
  { value: 'nvidia', label: 'filters.method.nvidia' },
];

/** Choosing a preset resets the expander to that preset's settings. */
export function expanderPreset(preset: ExpanderPreset): Partial<FilterKind> {
  const gate = preset === 'gate';
  return {
    preset,
    ratio: gate ? 10 : 2,
    thresholdDb: -40,
    attackMs: 10,
    releaseMs: gate ? 125 : 50,
    outputGainDb: 0,
    detector: 'rms',
  };
}
