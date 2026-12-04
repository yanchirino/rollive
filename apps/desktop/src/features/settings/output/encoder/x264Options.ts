import type { X264Preset } from '$src/shared/bindings/X264Preset';
import type { X264Profile } from '$src/shared/bindings/X264Profile';
import type { X264RateControl } from '$src/shared/bindings/X264RateControl';
import type { X264Tune } from '$src/shared/bindings/X264Tune';

export const X264_RATE_CONTROLS: readonly X264RateControl[] = ['cbr', 'abr', 'vbr', 'crf'];

export const X264_PRESETS: readonly X264Preset[] = [
  'ultrafast',
  'superfast',
  'veryfast',
  'faster',
  'fast',
  'medium',
  'slow',
  'slower',
  'veryslow',
  'placebo',
];

export const X264_PROFILES: readonly X264Profile[] = ['none', 'baseline', 'main', 'high'];

export const X264_TUNES: readonly X264Tune[] = [
  'none',
  'film',
  'animation',
  'grain',
  'stillImage',
  'psnr',
  'ssim',
  'fastDecode',
  'zeroLatency',
];
