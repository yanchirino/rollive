export interface ScaleMark {
  /** 0…1 along the scale. */
  at: number;
  label: string;
  tone: 'major' | 'minor' | 'clip';
}
