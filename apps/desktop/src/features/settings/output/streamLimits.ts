/** Ranges of the stream network settings, as the backend validates them. */
export const StreamLimits = {
  MaxRetryDelayS: 30,
  MaxRetries: 10_000,
  MaxDelayS: 1800,
  MaxDropMs: 60_000,
  Tracks: 6,
} as const;
