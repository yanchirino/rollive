<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { TRANSITION_DIRECTIONS } from './TRANSITION_DIRECTIONS';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';

  interface Props {
    kind: Kind<TransitionKind, 'swipe'>;
    onchange: (kind: Kind<TransitionKind, 'swipe'>) => void;
  }

  let { kind, onchange }: Props = $props();
</script>

<FormRow layout={FormRowLayout.Property} label={t('transition.direction')}>
  <Select
    value={kind.direction}
    label={t('transition.direction')}
    options={labelledOptions(TRANSITION_DIRECTIONS)}
    onchange={(direction) => onchange({ ...kind, direction })}
  />
</FormRow>
<FormRow layout={FormRowLayout.Property} label={t('transition.swipeIn')}>
  <Toggle
    checked={kind.swipeIn}
    label={t('transition.swipeIn')}
    onchange={(swipeIn) => onchange({ ...kind, swipeIn })}
  />
</FormRow>
