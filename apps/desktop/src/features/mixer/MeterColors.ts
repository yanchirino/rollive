import type { MeterZone } from './meterScale';

/** Resolved CSS colours a meter paints with. */
export interface MeterColors extends Record<MeterZone, string> {
  track: string;
}
