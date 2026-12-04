import type { MeterChannel } from './MeterChannel';

/** A channel's meter with the instants its holds were last set. */
export interface Held {
  channel: MeterChannel;
  peakHoldAt: number;
  inputPeakHoldAt: number;
}
