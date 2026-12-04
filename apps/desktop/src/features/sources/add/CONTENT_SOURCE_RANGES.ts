/** Allowed values of the content sources' numeric settings, as the backend enforces them. */
export const CONTENT_SOURCE_RANGES = {
  speedPercent: { min: 1, max: 200 },
  bufferingMb: { min: 0, max: 16 },
  reconnectDelaySec: { min: 1, max: 60 },
  slideTimeMs: { min: 50, max: 3_600_000 },
  transitionMs: { min: 0, max: 3_600_000 },
  slideshowSize: { min: 1, max: 8192 },
  browserSize: { min: 1, max: 8192 },
  browserFps: { min: 1, max: 60 },
  customWidth: { min: 0, max: 4096 },
  logLines: { min: 1, max: 1000 },
  fontSize: { min: 1, max: 4096 },
} as const;
