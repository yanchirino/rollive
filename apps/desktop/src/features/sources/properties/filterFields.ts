import type { Kind } from '$src/shared/types/Kind';
import type { FilterKind } from '$src/shared/bindings/FilterKind';
import type { MessageKey } from '$src/shared/i18n/types';

type Unit =
  | 'db'
  | 'ms'
  | 'hz'
  | 'ratio'
  | 'percent'
  | 'wholePercent'
  | 'pxPerSecond'
  | 'px'
  | 'degrees'
  | 'plain'
  | 'nits';

type NumberKey<K> = { [P in keyof K]: K[P] extends number ? P : never }[keyof K] & string;

export interface SliderField<K> {
  key: NumberKey<K>;
  label: MessageKey;
  min: number;
  max: number;
  step: number;
  unit: Unit;
  /** Only shown while this holds, for settings that apply to one mode of the filter. */
  shown?: (kind: K) => boolean;
}

type Fields = { [T in FilterKind['type']]?: SliderField<Kind<FilterKind, T>>[] };

export const unitKeys: Record<Unit, MessageKey> = {
  db: 'filters.unit.db',
  ms: 'filters.unit.ms',
  hz: 'filters.unit.hz',
  ratio: 'filters.unit.ratio',
  percent: 'filters.percent',
  wholePercent: 'filters.percent',
  pxPerSecond: 'filters.unit.pxPerSecond',
  px: 'filters.px',
  degrees: 'filters.unit.degrees',
  plain: 'filters.unit.plain',
  nits: 'filters.unit.nits',
};

const threshold = { label: 'filters.threshold', min: -60, max: 0, step: 0.1, unit: 'db' } as const;
const gateLevel = { min: -96, max: 0, step: 0.1, unit: 'db' } as const;
const gateTime = { min: 0, max: 10000, step: 1, unit: 'ms' } as const;
const attack = { label: 'filters.attack', min: 1, max: 500, step: 1, unit: 'ms' } as const;
const shortAttack = { ...attack, max: 100 } as const;
const release = { label: 'filters.release', min: 1, max: 1000, step: 1, unit: 'ms' } as const;
const ratio = { label: 'filters.ratio', min: 1, max: 32, step: 0.5, unit: 'ratio' } as const;
const output = { label: 'filters.outputGain', min: -32, max: 32, step: 0.1, unit: 'db' } as const;
const amount = { label: 'filters.amount', min: 0, max: 1, step: 0.01, unit: 'percent' } as const;
const band = { min: -20, max: 20, step: 0.1, unit: 'db' } as const;
const speed = { min: -500, max: 500, step: 10, unit: 'pxPerSecond' } as const;
const keyRange = { min: 1, max: 1000, step: 1, unit: 'plain' } as const;
const edge = { min: -8192, max: 8192, step: 1, unit: 'px' } as const;
const extent = { min: 1, max: 8192, step: 1, unit: 'px' } as const;
const whiteLevel = { min: 80, max: 480, step: 1, unit: 'nits' } as const;
const maxNits = { min: 5, max: 10000, step: 1, unit: 'nits' } as const;
const relative = (kind: { relative: boolean }) => kind.relative;
const absolute = (kind: { relative: boolean }) => !kind.relative;

/** Sliders each filter shows, with ranges in the units the backend stores. */
export const filterFields: Fields = {
  colorCorrection: [
    { key: 'gamma', label: 'filters.gamma', min: -3, max: 3, step: 0.01, unit: 'plain' },
    { key: 'contrast', label: 'filters.contrast', min: -4, max: 4, step: 0.01, unit: 'plain' },
    { key: 'brightness', label: 'filters.brightness', min: -1, max: 1, step: 0.01, unit: 'plain' },
    { key: 'saturation', label: 'filters.saturation', min: -1, max: 5, step: 0.01, unit: 'plain' },
    { key: 'hueShift', label: 'filters.hueShift', min: -180, max: 180, step: 1, unit: 'degrees' },
    { key: 'opacity', label: 'filters.opacity', min: 0, max: 1, step: 0.01, unit: 'percent' },
  ],
  chromaKey: [
    { key: 'similarity', label: 'filters.similarity', ...keyRange },
    { key: 'smoothness', label: 'filters.smoothness', ...keyRange },
    { key: 'spill', label: 'filters.spill', ...keyRange },
  ],
  colorKey: [
    { key: 'similarity', label: 'filters.similarity', ...keyRange },
    { key: 'smoothness', label: 'filters.smoothness', ...keyRange },
  ],
  lut: [{ key: 'amount', ...amount }],
  cropPad: [
    { key: 'left', label: 'filters.left', ...edge, shown: relative },
    { key: 'top', label: 'filters.top', ...edge, shown: relative },
    { key: 'right', label: 'filters.right', ...edge, shown: relative },
    { key: 'bottom', label: 'filters.bottom', ...edge, shown: relative },
    { key: 'left', label: 'filters.x', ...edge, shown: absolute },
    { key: 'top', label: 'filters.y', ...edge, shown: absolute },
    { key: 'width', label: 'filters.width', ...extent, min: 0, shown: absolute },
    { key: 'height', label: 'filters.height', ...extent, min: 0, shown: absolute },
  ],
  sharpen: [{ key: 'amount', ...amount }],
  imageMask: [{ key: 'opacity', ...amount, label: 'filters.opacity' }],
  lumaKey: [
    { key: 'max', ...amount, label: 'filters.lumaMax' },
    { key: 'maxSmooth', ...amount, label: 'filters.lumaMaxSmooth' },
    { key: 'min', ...amount, label: 'filters.lumaMin' },
    { key: 'minSmooth', ...amount, label: 'filters.lumaMinSmooth' },
  ],
  scroll: [
    { key: 'horizontal', label: 'filters.horizontal', ...speed },
    { key: 'vertical', label: 'filters.vertical', ...speed },
    { key: 'width', label: 'filters.width', ...extent, shown: (kind) => kind.limitWidth },
    { key: 'height', label: 'filters.height', ...extent, shown: (kind) => kind.limitHeight },
  ],
  renderDelay: [{ key: 'ms', label: 'filters.delay', min: 0, max: 500, step: 1, unit: 'ms' }],
  asyncDelay: [{ key: 'ms', label: 'filters.delay', min: 0, max: 20000, step: 10, unit: 'ms' }],
  hdrTonemap: [
    { key: 'sdrWhiteLevelNits', label: 'filters.sdrWhiteLevel', ...whiteLevel },
    { key: 'hdrInputMaximumNits', label: 'filters.hdrInputMaximum', ...maxNits },
    { key: 'hdrOutputMaximumNits', label: 'filters.hdrOutputMaximum', ...maxNits },
    { key: 'sdrInputMaximumNits', label: 'filters.sdrInputMaximum', ...maxNits },
    { key: 'sdrOutputMaximumNits', label: 'filters.sdrOutputMaximum', ...maxNits },
  ],
  sdrOnHdr: [
    { key: 'sdrWhiteLevelNits', label: 'filters.sdrWhiteLevel', ...whiteLevel },
    {
      key: 'power',
      label: 'filters.power',
      min: 1.8,
      max: 2.6,
      step: 0.1,
      unit: 'plain',
      shown: (kind) => kind.gamma === 'power',
    },
  ],
  backgroundRemoval: [
    { key: 'threshold', label: 'filters.threshold', min: 0, max: 1, step: 0.01, unit: 'plain' },
    {
      key: 'processingInterval',
      label: 'filters.processingInterval',
      min: 1,
      max: 4,
      step: 1,
      unit: 'plain',
    },
  ],
  blur: [{ key: 'intensity', ...amount, label: 'filters.intensity' }],
  backgroundBlur: [{ key: 'intensity', ...amount, label: 'filters.intensity' }],
  noiseSuppression: [
    {
      key: 'suppressLevelDb',
      label: 'filters.suppressLevel',
      min: -60,
      max: 0,
      step: 1,
      unit: 'db',
      shown: (kind) => kind.method === 'speex',
    },
    {
      key: 'intensity',
      label: 'filters.intensity',
      min: 0,
      max: 1,
      step: 0.01,
      unit: 'percent',
      shown: (kind) => kind.method === 'nvidia',
    },
  ],
  polarity: [],
  gain: [{ key: 'db', label: 'filters.gain', min: -30, max: 30, step: 0.5, unit: 'db' }],
  highPass: [
    { key: 'frequency', label: 'filters.frequency', min: 20, max: 300, step: 1, unit: 'hz' },
  ],
  noiseGate: [
    { key: 'openThresholdDb', label: 'filters.openThreshold', ...gateLevel },
    { key: 'closeThresholdDb', label: 'filters.closeThreshold', ...gateLevel },
    { key: 'attackMs', label: 'filters.attack', ...gateTime },
    { key: 'holdMs', label: 'filters.hold', ...gateTime },
    { key: 'releaseMs', label: 'filters.release', ...gateTime },
  ],
  compressor: [
    { key: 'ratio', ...ratio },
    { key: 'thresholdDb', ...threshold },
    { key: 'attackMs', ...attack },
    { key: 'releaseMs', ...release },
    { key: 'outputGainDb', ...output },
  ],
  expander: [
    { key: 'ratio', ...ratio, max: 20, step: 0.1 },
    { key: 'thresholdDb', ...threshold },
    { key: 'attackMs', ...shortAttack },
    { key: 'releaseMs', ...release },
    { key: 'outputGainDb', ...output },
  ],
  upwardCompressor: [
    { key: 'ratio', ...ratio, min: 0, max: 1, step: 0.01 },
    { key: 'thresholdDb', ...threshold },
    { key: 'attackMs', ...shortAttack },
    { key: 'releaseMs', ...release },
    { key: 'outputGainDb', ...output },
    { key: 'kneeDb', label: 'filters.knee', min: 0, max: 20, step: 0.1, unit: 'db' },
  ],
  limiter: [
    { key: 'thresholdDb', ...threshold },
    { key: 'releaseMs', ...release },
  ],
  equalizer: [
    { key: 'lowDb', label: 'filters.low', ...band },
    { key: 'midDb', label: 'filters.mid', ...band },
    { key: 'highDb', label: 'filters.high', ...band },
  ],
  exciter: [
    { key: 'frequency', label: 'filters.frequency', min: 1000, max: 10000, step: 100, unit: 'hz' },
    { key: 'amount', ...amount },
  ],
  bassBoost: [
    { key: 'frequency', label: 'filters.frequency', min: 40, max: 300, step: 5, unit: 'hz' },
    { key: 'amount', ...amount },
    { key: 'thresholdDb', ...threshold },
    { key: 'ratio', ...ratio },
    { key: 'attackMs', ...attack },
    { key: 'releaseMs', ...release },
    { key: 'makeupDb', label: 'filters.makeup', min: 0, max: 32, step: 0.5, unit: 'db' },
  ],
  monitor: [
    { key: 'volume', label: 'filters.volume', min: 0, max: 100, step: 1, unit: 'wholePercent' },
  ],
};

/** The sliders `kind` shows right now. */
export function slidersOf(kind: FilterKind): readonly SliderField<FilterKind>[] {
  const fields = (filterFields[kind.type] ?? []) as readonly SliderField<FilterKind>[];
  return fields.filter((field) => field.shown?.(kind) ?? true);
}
