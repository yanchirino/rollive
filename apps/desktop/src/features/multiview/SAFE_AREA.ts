/** Margins as fractions of the frame: broadcast action- and graphics-safe, and 4:3 inside 16:9. */
export const SAFE_AREA = {
  action: 0.035,
  graphics: 0.05,
  fourByThree: 0.1625,
  /** Length of the centre marks drawn in from the left, top and right edges. */
  mark: 0.1,
} as const;
