export const SplitBy = {
  None: 'none',
  Time: 'time',
  Size: 'size',
} as const;

export type SplitBy = (typeof SplitBy)[keyof typeof SplitBy];

/** Values a new split starts with, in minutes and megabytes. */
export const SPLIT_DEFAULT_MINUTES = 15;
export const SPLIT_DEFAULT_MEGABYTES = 2048;

export const SPLIT_MAX_MINUTES = 525_600;
export const SPLIT_MAX_MEGABYTES = 1_048_576;
