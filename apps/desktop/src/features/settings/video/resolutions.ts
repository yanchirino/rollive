import type { Size } from '../../transform/Size';

/** Sizes offered as presets wherever a resolution is chosen, largest first. */
export const RESOLUTIONS: readonly Size[] = [
  { width: 3840, height: 2160 },
  { width: 2560, height: 1440 },
  { width: 1920, height: 1080 },
  { width: 1280, height: 720 },
  { width: 854, height: 480 },
  { width: 640, height: 360 },
];

export const MAX_SIDE = 16384;

export const MIN_SIDE = 2;
