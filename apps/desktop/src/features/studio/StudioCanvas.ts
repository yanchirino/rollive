export const StudioCanvas = {
  Main: 'main',
  Vertical: 'vertical',
} as const;

/** The canvas whose scenes the operator is working on. */
export type StudioCanvas = (typeof StudioCanvas)[keyof typeof StudioCanvas];
