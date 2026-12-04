import { MS_PER_SECOND } from '$src/shared/units/units';
import type { Held } from './Held';
import type { MeterChannel } from './MeterChannel';
import { METER_MIN_DB } from './meterScale';

const PEAK_HOLD_MS = 20_000;
const INPUT_PEAK_HOLD_MS = 1_000;

export const silentChannel = (): MeterChannel => ({
  peak: METER_MIN_DB,
  peakHold: METER_MIN_DB,
  inputPeakHold: METER_MIN_DB,
});

/** Peaks jump up and fall at the decay rate; holds stay 20 s (input peaks 1 s) unless beaten. */
export function follow(
  previous: Held | undefined,
  peak: number,
  inputPeak: number,
  now: number,
  decayPerSecond: number,
  elapsedMs: number,
): Held {
  const last = previous?.channel ?? silentChannel();
  const fallen = last.peak - (decayPerSecond * elapsedMs) / MS_PER_SECOND;
  const keepHold = previous && last.peakHold > peak && now - previous.peakHoldAt <= PEAK_HOLD_MS;
  const keepInput =
    previous &&
    last.inputPeakHold > inputPeak &&
    now - previous.inputPeakHoldAt <= INPUT_PEAK_HOLD_MS;
  return {
    channel: {
      peak: peak >= last.peak ? peak : Math.max(peak, fallen),
      peakHold: keepHold ? last.peakHold : peak,
      inputPeakHold: keepInput ? last.inputPeakHold : inputPeak,
    },
    peakHoldAt: keepHold ? previous.peakHoldAt : now,
    inputPeakHoldAt: keepInput ? previous.inputPeakHoldAt : now,
  };
}
