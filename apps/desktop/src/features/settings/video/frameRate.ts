import type { FrameRate } from '$src/shared/bindings/FrameRate';

const HUNDREDTHS = 100;

/** Frames per second of the fraction, to two decimals (29.97 for 30000/1001). */
export function frameRate(rate: FrameRate): number {
  return Math.round((rate.num / Math.max(1, rate.den)) * HUNDREDTHS) / HUNDREDTHS;
}
