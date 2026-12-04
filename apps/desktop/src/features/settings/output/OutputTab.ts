export const OutputTab = {
  Stream: 'stream',
  Recording: 'recording',
  Audio: 'audio',
  Replay: 'replay',
} as const;

export type OutputTab = (typeof OutputTab)[keyof typeof OutputTab];
