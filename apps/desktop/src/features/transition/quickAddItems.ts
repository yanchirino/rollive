import type { Transitions } from '$src/shared/bindings/Transitions';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { addQuickTransition } from './transitionCommands';
import { transitionLabel } from './transitionLabel';

/** Choices for a new quick transition: to black, then each transition. */
export function quickAddItems(transitions: Transitions): MenuItem[] {
  const fade = transitions.list.find((tr) => tr.kind.type === 'fade');
  return [
    ...(fade
      ? [
          {
            label: t('transition.fadeToBlack'),
            onselect: () => addQuickTransition(fade.id, transitions.durationMs, true),
          },
        ]
      : []),
    ...transitions.list.map((transition) => ({
      label: transitionLabel(transition, t),
      onselect: () => addQuickTransition(transition.id, transitions.durationMs, false),
    })),
  ];
}
