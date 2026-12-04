<script lang="ts">
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
  import type { Kind } from '$src/shared/types/Kind';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { TRANSITION_DIRECTIONS } from './TRANSITION_DIRECTIONS';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';

  interface Props {
    kind: Kind<TransitionKind, 'slide'>;
    onchange: (kind: Kind<TransitionKind, 'slide'>) => void;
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
