import type { EasingKind } from '$src/shared/bindings/EasingKind';
import type { MessageKey } from '$src/shared/i18n/types';

export const EASING_KINDS: Record<EasingKind, MessageKey> = {
  none: 'transition.easing.none',
  in: 'transition.easing.in',
  out: 'transition.easing.out',
  inOut: 'transition.easing.inOut',
};
