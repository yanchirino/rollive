/** Waits between attempts to reach the studio again after the connection drops. */
export const RECONNECT_DELAYS_MS = [500, 1000, 2000, 4000] as const;
