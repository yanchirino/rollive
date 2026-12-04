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

/** 0…1 position of `db` on the meter. */
export function scaleOf(db: number): number {
  return clamp((db - METER_MIN_DB) / (METER_MAX_DB - METER_MIN_DB), 0, 1);
}
