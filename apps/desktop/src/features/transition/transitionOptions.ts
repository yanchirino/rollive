import type { Transition } from '$src/shared/bindings/Transition';
import type { TransitionId } from '$src/shared/bindings/TransitionId';
import { t } from '$src/shared/i18n/translator.svelte';
import { transitionLabel } from './transitionLabel';

/** Select options naming each transition of `list`. */
export function transitionOptions(
  list: readonly Transition[],
): { value: TransitionId; label: string }[] {
  return list.map((tr) => ({ value: tr.id, label: transitionLabel(tr, t) }));
}
