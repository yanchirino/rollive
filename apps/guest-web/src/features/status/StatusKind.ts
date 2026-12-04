export const StatusKind = {
  Reconnecting: 'reconnecting',
  Denied: 'denied',
  Removed: 'removed',
  Full: 'full',
  Left: 'left',
  NoMedia: 'noMedia',
  Insecure: 'insecure',
} as const;

export type StatusKind = (typeof StatusKind)[keyof typeof StatusKind];
