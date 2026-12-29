import type { QuickTransition } from '$src/shared/bindings/QuickTransition';
import type { Transition } from '$src/shared/bindings/Transition';
import { t } from '$src/shared/i18n/translator.svelte';
import { hasDuration } from './hasDuration';
import { transitionLabel } from './transitionLabel';
import { isInstantCut } from './instantCut';

/** The button text of a quick transition: its transition, and its duration when it has one. */
export function quickLabel(quick: QuickTransition, list: readonly Transition[]): string {
  if (quick.toBlack) return t('transition.fadeToBlack');
  if (isInstantCut(quick.transition)) return t('transition.cut');
  const transition = list.find((tr) => tr.id === quick.transition);
  if (!transition) return '';
  const name = transitionLabel(transition, t);
  return hasDuration(transition.kind.type)
    ? t('transition.withDuration', { name, ms: quick.durationMs })
    : name;
}
