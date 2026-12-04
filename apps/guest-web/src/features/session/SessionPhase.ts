export const SessionPhase = {
  Form: 'form',
  Waiting: 'waiting',
  Live: 'live',
  Reconnecting: 'reconnecting',
  Ended: 'ended',
} as const;

export type SessionPhase = (typeof SessionPhase)[keyof typeof SessionPhase];
