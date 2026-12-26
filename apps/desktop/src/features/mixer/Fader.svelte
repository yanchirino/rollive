<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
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

<input
  type="range"
  min="0"
  max="1"
  step={STEP}
  value={position}
  aria-label={t('mixer.volume', { name })}
  aria-valuetext={t('mixer.db', { value: faderToDb(position).toFixed(1) })}
  style:--fill="{position * PERCENT}%"
  oninput={(e) => (position = Number(e.currentTarget.value))}
  onchange={(e) => onchange(faderToDb(Number(e.currentTarget.value)))}
/>

<style>
  input {
    --knob: 14px;

    display: block;
    width: 100%;
    height: var(--knob);
    margin: 0;
    appearance: none;
    background: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(
      to right,
      var(--color-accent-default) var(--fill),
      var(--color-border-default) var(--fill)
    );
  }

  input::-webkit-slider-thumb {
    width: var(--knob);
    height: var(--knob);
    margin-top: calc((4px - var(--knob)) / 2);
    border: none;
    border-radius: 50%;
    appearance: none;
    background: var(--color-text-primary);
  }

  input:focus-visible {
    outline: none;
  }

  input:focus-visible::-webkit-slider-thumb {
    box-shadow: 0 0 0 3px var(--color-accent-subtle);
  }
</style>
