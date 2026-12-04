import type { TransitionKind } from '$src/shared/bindings/TransitionKind';

/** Kinds a setup can hold several of; cut and fade exist once. */
export const ADDABLE_KINDS = [
  'swipe',
  'slide',
  'stinger',
  'fadeToColor',
  'lumaWipe',
  'move',
] as const satisfies readonly TransitionKind['type'][];

export type AddableKind = (typeof ADDABLE_KINDS)[number];
