<script lang="ts">
  import Range from '$src/shared/ui/Range.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { dbToFader, faderToDb } from './faderScale';

  interface Props {
    volumeDb: number;
    /** Name of the source whose volume it sets. */
    name: string;
    onchange: (volumeDb: number) => void;
  }

  let { volumeDb, name, onchange }: Props = $props();
  const STEP = 0.001;
  // Follows the knob while dragging; the setup only changes on release.
  let position = $derived(dbToFader(volumeDb));
</script>

<Range
  value={position}
  min={0}
  max={1}
  step={STEP}
  label={t('mixer.volume', { name })}
  valueText={t('mixer.db', { value: faderToDb(position).toFixed(1) })}
  oninput={(value) => (position = value)}
  onchange={(value) => onchange(faderToDb(value))}
/>
