import type { QuickTransitionId } from '$src/shared/bindings/QuickTransitionId';
import type { TransitionId } from '$src/shared/bindings/TransitionId';

/** What the transitions window shows the properties of. */
export type TransitionsSelection =
  { type: 'transition'; id: TransitionId } | { type: 'quick'; id: QuickTransitionId };
