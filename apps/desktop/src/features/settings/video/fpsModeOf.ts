import type { FrameRate } from '$src/shared/bindings/FrameRate';
import { FpsMode } from './FpsMode';

/** The way the frame rate input shows the setup's fraction. */
export function fpsModeOf(rate: FrameRate, common: readonly FrameRate[]): FpsMode {
  if (common.some((c) => c.num === rate.num && c.den === rate.den)) {
    return FpsMode.Common;
  }
  return rate.den === 1 ? FpsMode.Integer : FpsMode.Fraction;
}
