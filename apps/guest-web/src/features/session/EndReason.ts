export const EndReason = {
  Left: 'left',
  Denied: 'denied',
  Removed: 'removed',
} as const;

export type EndReason = (typeof EndReason)[keyof typeof EndReason];
