import type { BackgroundRemovalMode } from '$src/shared/bindings/BackgroundRemovalMode';
import type { KeyColor } from '$src/shared/bindings/KeyColor';
import type { ScaleResolution } from '$src/shared/bindings/ScaleResolution';
import type { ScaleSampling } from '$src/shared/bindings/ScaleSampling';
import type { SdrGamma } from '$src/shared/bindings/SdrGamma';
import type { ToneTransform } from '$src/shared/bindings/ToneTransform';
import type { MessageKey } from '$src/shared/i18n/types';
import { RESOLUTIONS } from '../../settings/video/resolutions';

type Choice<T> = { value: T; label: MessageKey };

export const CUSTOM_KEY = 'custom';
export type KeyChoice = Exclude<KeyColor, { custom: number }> | typeof CUSTOM_KEY;

const custom: Choice<KeyChoice> = { value: CUSTOM_KEY, label: 'filters.customColor' };
const named: readonly Choice<KeyChoice>[] = [
  { value: 'green', label: 'filters.green' },
  { value: 'blue', label: 'filters.blue' },
  { value: 'magenta', label: 'filters.magenta' },
];

/** Backdrops a chroma key offers; it has no red, unlike a colour key. */
export const chromaKeyChoices: readonly Choice<KeyChoice>[] = [...named, custom];
export const colorKeyChoices: readonly Choice<KeyChoice>[] = [
  ...named,
  { value: 'red', label: 'filters.red' },
  custom,
];

export const keyChoiceOf = (color: KeyColor): KeyChoice =>
  typeof color === 'string' ? color : CUSTOM_KEY;

export const samplings: readonly Choice<ScaleSampling>[] = [
  { value: 'point', label: 'filters.sampling.point' },
  { value: 'bilinear', label: 'filters.sampling.bilinear' },
  { value: 'bicubic', label: 'filters.sampling.bicubic' },
  { value: 'lanczos', label: 'filters.sampling.lanczos' },
  { value: 'area', label: 'filters.sampling.area' },
];

export const removalModes: readonly Choice<BackgroundRemovalMode>[] = [
  { value: 'quality', label: 'filters.removal.quality' },
  { value: 'performance', label: 'filters.removal.performance' },
  { value: 'qualityChair', label: 'filters.removal.qualityChair' },
  { value: 'performanceChair', label: 'filters.removal.performanceChair' },
];

export const toneTransforms: readonly Choice<ToneTransform>[] = [
  { value: 'sdrReinhard', label: 'filters.tone.sdrReinhard' },
  { value: 'hdrMaxRgb', label: 'filters.tone.hdrMaxRgb' },
  { value: 'sdrMaxRgb', label: 'filters.tone.sdrMaxRgb' },
];

export const sdrGammas: readonly Choice<SdrGamma>[] = [
  { value: 'srgb', label: 'filters.gamma.srgb' },
  { value: 'power', label: 'filters.gamma.power' },
];

const ASPECTS: readonly [number, number][] = [
  [16, 9],
  [4, 3],
  [1, 1],
  [9, 16],
  [21, 9],
];

/** A scale resolution as a select value. */
export function resolutionKey(resolution: ScaleResolution): string {
  switch (resolution.type) {
    case 'aspect':
      return `aspect:${resolution.width}:${resolution.height}`;
    case 'size':
      return `size:${resolution.width}x${resolution.height}`;
    default:
      return resolution.type;
  }
}

export function resolutionOptions(current: ScaleResolution): ScaleResolution[] {
  const options: ScaleResolution[] = [
    { type: 'none' },
    { type: 'base' },
    ...ASPECTS.map(([width, height]) => ({ type: 'aspect' as const, width, height })),
    ...RESOLUTIONS.map(({ width, height }) => ({ type: 'size' as const, width, height })),
  ];
  const known = options.some((o) => resolutionKey(o) === resolutionKey(current));
  return known ? options : [...options, current];
}
