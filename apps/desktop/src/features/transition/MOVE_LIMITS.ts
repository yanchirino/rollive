/** Mirrors `CURVE_RANGE` and `ZOOM_PERCENT_RANGE` in rollive-scene. */
export const MOVE_LIMITS = {
  curve: { min: -2, max: 2, step: 0.05 },
  zoom: { min: 0, max: 200, step: 1 },
  switchPoint: { min: 0, max: 100, step: 1 },
} as const;
