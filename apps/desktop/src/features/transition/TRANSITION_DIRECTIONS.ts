import type { TransitionDirection } from '$src/shared/bindings/TransitionDirection';
import type { MessageKey } from '$src/shared/i18n/types';

export const TRANSITION_DIRECTIONS: Record<TransitionDirection, MessageKey> = {
  left: 'transition.direction.left',
  right: 'transition.direction.right',
  up: 'transition.direction.up',
  down: 'transition.direction.down',
};
