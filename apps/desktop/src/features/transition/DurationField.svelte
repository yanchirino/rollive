<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { TRANSITION_DURATION } from './TRANSITION_DURATION';

  interface Props {
    value: number;
    label: string;
    onchange: (durationMs: number) => void;
  }

  let { value, label, onchange }: Props = $props();
</script>

<NumberField
  {value}
  {label}
  min={TRANSITION_DURATION.min}
  max={TRANSITION_DURATION.max}
  suffix={t('units.ms')}
  {onchange}
/>
