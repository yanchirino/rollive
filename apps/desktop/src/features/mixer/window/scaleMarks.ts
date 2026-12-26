import { dbToFader, FADER_MIN_DB } from '../faderScale';
import { CLIP_DB, METER_MAX_DB, METER_MIN_DB, scaleOf } from '../meterScale';
import type { ScaleMark } from './ScaleMark';

const MAJOR_DB = 10;
const MINOR_DB = 5;
const FADER_DB = [-60, -40, -30, -20, -10, -5, 0] as const;

/** A label every 10 dB, a short tick halfway and one where clipping starts. */
export function meterMarks(): ScaleMark[] {
  const marks: ScaleMark[] = [{ at: scaleOf(CLIP_DB), label: '', tone: 'clip' }];
  for (let db = METER_MIN_DB; db <= METER_MAX_DB; db += MINOR_DB) {
    const major = db % MAJOR_DB === 0;
    marks.push({
      at: scaleOf(db),
      label: major ? String(db) : '',
      tone: major ? 'major' : 'minor',
    });
  }
  return marks;
}

/** The fader's own curve, silence included. */
export function faderMarks(silence: string): ScaleMark[] {
  return [
    { at: dbToFader(FADER_MIN_DB), label: silence, tone: 'major' },
    ...FADER_DB.map((db): ScaleMark => ({ at: dbToFader(db), label: String(db), tone: 'major' })),
  ];
}
