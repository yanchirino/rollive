import type { ColorFormat } from '$src/shared/bindings/ColorFormat';
import type { ColorSpace } from '$src/shared/bindings/ColorSpace';

export const COLOR_FORMAT_NAMES: Record<ColorFormat, string> = {
  nv12: 'NV12',
  i420: 'I420',
  i444: 'I444',
  p010: 'P010',
  i010: 'I010',
  p216: 'P216',
  p416: 'P416',
  rgb: 'BGRA',
};

export const COLOR_SPACE_NAMES: Record<ColorSpace, string> = {
  srgb: 'sRGB',
  bt709: 'Rec. 709',
  bt601: 'Rec. 601',
  bt2100Pq: 'Rec. 2100 (PQ)',
  bt2100Hlg: 'Rec. 2100 (HLG)',
};

/** Nits ranges the color conversion accepts. */
export const NitsLimits = {
  MinSdrWhite: 80,
  MaxSdrWhite: 480,
  MinHdrPeak: 400,
  MaxHdrPeak: 10_000,
} as const;
