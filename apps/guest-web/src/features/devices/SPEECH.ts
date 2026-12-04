/** Tuned so steady room noise does not count as speaking. */
export const SPEECH = { level: 0.04, holdMs: 600, quietMs: 3000, cooldownMs: 30000 } as const;
