import type { Transition } from '$src/shared/bindings/Transition';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import type { MessageKey } from '$src/shared/i18n/types';

const KIND_LABELS: Record<TransitionKind['type'], MessageKey> = {
  cut: 'transition.cut',
  fade: 'transition.fade',
  swipe: 'transition.swipe',
  slide: 'transition.slide',
  stinger: 'transition.stinger',
  fadeToColor: 'transition.fadeToColor',
  lumaWipe: 'transition.lumaWipe',
  move: 'transition.move',
};

/** The key naming `kind`, shown for transitions without a name of their own. */
export function kindLabel(kind: TransitionKind['type']): MessageKey {
  return KIND_LABELS[kind];
}

/** The transition's own name, or its kind's when it has none. */
export function transitionLabel(transition: Transition, translate: (key: MessageKey) => string) {
  return transition.name || translate(kindLabel(transition.kind.type));
}
