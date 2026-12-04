export const AudioFilter = {
  Active: 'active',
  All: 'all',
} as const;

export type AudioFilter = (typeof AudioFilter)[keyof typeof AudioFilter];
