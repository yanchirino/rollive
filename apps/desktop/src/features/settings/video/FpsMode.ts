export const FpsMode = {
  Common: 'common',
  Integer: 'integer',
  Fraction: 'fraction',
} as const;

export type FpsMode = (typeof FpsMode)[keyof typeof FpsMode];
