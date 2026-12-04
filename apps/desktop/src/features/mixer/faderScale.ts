/** Lowest volume a fader stores; the engine treats it as silence. */
export const FADER_MIN_DB = -96;
export const FADER_MAX_DB = 0;
/** Volume the advanced audio field accepts above the fader's top. */
export const VOLUME_MAX_DB = 26;
const OFFSET_DB = 6;
const SPAN = (OFFSET_DB - FADER_MIN_DB) / OFFSET_DB;

/**
 * Fader position 0…1 to dB on a log curve that gives the upper range most of the travel.
 * The bottom is silence.
 */
export function faderToDb(position: number): number {
  if (position >= 1) return FADER_MAX_DB;
  if (position <= 0) return FADER_MIN_DB;
  return OFFSET_DB - (OFFSET_DB - FADER_MIN_DB) * SPAN ** -position;
}

export function dbToFader(db: number): number {
  if (db >= FADER_MAX_DB) return 1;
  if (db <= FADER_MIN_DB) return 0;
  return -Math.log((OFFSET_DB - db) / (OFFSET_DB - FADER_MIN_DB)) / Math.log(SPAN);
}
