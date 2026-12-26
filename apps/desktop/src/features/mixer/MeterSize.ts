/** Bar and segment measures of a meter, in CSS pixels. */
export interface MeterSize {
  bar: number;
  gap: number;
  /** Distance between the starts of two segments. */
  pitch: number;
  segmentGap: number;
}

export const COMPACT_METER: MeterSize = { bar: 4, gap: 2, pitch: 4, segmentGap: 1.5 };
export const LARGE_METER: MeterSize = { bar: 12, gap: 6, pitch: 8, segmentGap: 2 };
