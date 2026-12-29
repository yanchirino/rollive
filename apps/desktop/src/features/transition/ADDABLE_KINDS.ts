import type { TransitionKind } from '$src/shared/bindings/TransitionKind';

/** Kinds that can be added; move and fade are unique defaults. */
export const ADDABLE_KINDS = [
  'cut',
  'swipe',
  'slide',
  'stinger',
  'fadeToColor',
  'lumaWipe',
] as const satisfies readonly TransitionKind['type'][];

export type AddableKind = (typeof ADDABLE_KINDS)[number];
