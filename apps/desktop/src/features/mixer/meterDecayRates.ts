import type { MeterDecay } from '$src/shared/bindings/MeterDecay';

/** dB per second a meter bar falls after a peak. */
export const meterDecayRates: Record<MeterDecay, number> = {
  fast: 23.53,
  medium: 11.76,
  slow: 8.57,
};
