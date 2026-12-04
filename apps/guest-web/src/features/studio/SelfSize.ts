export const SelfSize = {
  Minimized: 'minimized',
  Normal: 'normal',
  Large: 'large',
} as const;

export type SelfSize = (typeof SelfSize)[keyof typeof SelfSize];
