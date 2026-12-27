import { clamp } from '$src/shared/math/clamp';
export const METER_MIN_DB = -60;
export const METER_MAX_DB = 0;
export const WARN_DB = -20;
export const CLIP_DB = -9;

export type MeterZone = 'ok' | 'warn' | 'clip';

export function zoneOf(db: number): MeterZone {
  if (db >= CLIP_DB) return 'clip';
  return db >= WARN_DB ? 'warn' : 'ok';
}

/** Where each zone starts and ends, quietest first. */
export const METER_ZONES: readonly { zone: MeterZone; from: number; to: number }[] = [
  { zone: 'ok', from: METER_MIN_DB, to: WARN_DB },
  { zone: 'warn', from: WARN_DB, to: CLIP_DB },
  { zone: 'clip', from: CLIP_DB, to: METER_MAX_DB },
];

/** 0…1 position of `db` on the meter. */
export function scaleOf(db: number): number {
  return clamp((db - METER_MIN_DB) / (METER_MAX_DB - METER_MIN_DB), 0, 1);
}
