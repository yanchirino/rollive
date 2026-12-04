import type { EasingFunction } from '$src/shared/bindings/EasingFunction';
import type { MessageKey } from '$src/shared/i18n/types';

export const EASING_FUNCTIONS: Record<EasingFunction, MessageKey> = {
  quadratic: 'transition.easingFunction.quadratic',
  cubic: 'transition.easingFunction.cubic',
  quartic: 'transition.easingFunction.quartic',
  quintic: 'transition.easingFunction.quintic',
  sine: 'transition.easingFunction.sine',
  circular: 'transition.easingFunction.circular',
  exponential: 'transition.easingFunction.exponential',
  elastic: 'transition.easingFunction.elastic',
  bounce: 'transition.easingFunction.bounce',
  back: 'transition.easingFunction.back',
};
