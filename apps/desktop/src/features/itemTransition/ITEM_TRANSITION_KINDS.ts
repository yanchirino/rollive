import type { TransitionKind } from '$src/shared/bindings/TransitionKind';

export type ItemTransitionKind = Extract<TransitionKind['type'], 'cut' | 'fade'>;

/** Kinds an item can play; the others need settings an item does not edit. */
export const ITEM_TRANSITION_KINDS: readonly ItemTransitionKind[] = ['cut', 'fade'];
