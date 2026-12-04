<script lang="ts">
  import DurationField from './DurationField.svelte';
  import { Trash2 } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { QuickTransition } from '$src/shared/bindings/QuickTransition';
  import type { Transitions } from '$src/shared/bindings/Transitions';
  import PropertiesCard from './PropertiesCard.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { hasDuration } from './hasDuration';
  import { removeQuickTransition, updateQuickTransition } from './transitionCommands';
  import { transitionOptions } from './transitionOptions';

  interface Props {
    quick: QuickTransition;
    transitions: Transitions;
  }

  let { quick, transitions }: Props = $props();
  const options = $derived(transitionOptions(transitions.list));
  const kind = $derived(transitions.list.find((tr) => tr.id === quick.transition)?.kind.type);
  const update = (change: Partial<QuickTransition>) =>
    updateQuickTransition({ ...quick, ...change });
</script>

{#snippet actions()}
  <IconButton
    icon={Trash2}
    tone="danger"
    label={t('transition.quickRemove')}
    onclick={() => removeQuickTransition(quick.id)}
  />
{/snippet}

<PropertiesCard title={t('transition.quickTitle')} {actions}>
  <FormRow layout={FormRowLayout.Property} label={t('transition.kind')}>
    <Select
      value={quick.transition}
      label={t('transition.kind')}
      {options}
      onchange={(transition) => update({ transition })}
    />
  </FormRow>
  {#if kind && hasDuration(kind)}
    <FormRow layout={FormRowLayout.Property} label={t('transition.duration')}>
      <DurationField
        value={quick.durationMs}
        label={t('transition.duration')}
        onchange={(durationMs) => update({ durationMs })}
      />
    </FormRow>
  {/if}
  <FormRow layout={FormRowLayout.Property} label={t('transition.toBlack')}>
    <Toggle
      checked={quick.toBlack}
      label={t('transition.toBlack')}
      onchange={(toBlack) => update({ toBlack })}
    />
  </FormRow>
</PropertiesCard>
