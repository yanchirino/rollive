<script lang="ts">
  import { Settings2, Volume2 } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Source } from '$src/shared/bindings/Source';
  import type { SourceAudio } from '$src/shared/bindings/SourceAudio';
  import { sourceIcon } from '../../sources/sourceIcon';
  import { setSourceAudio } from '../../setups/setupStore.svelte';
  import { openView } from '../../studio/studioStore.svelte';
  import { View } from '../../studio/View';
  import Fader from '../Fader.svelte';
  import { FADER_MIN_DB, VOLUME_MAX_DB } from '../faderScale';
  import { levels } from '../levels.svelte';
  import Meter from '../Meter.svelte';
  import { LARGE_METER } from '../MeterSize';
  import { zoneOf } from '../meterScale';
  import MixerButton from '../MixerButton.svelte';
  import MuteButton from '../MuteButton.svelte';
  import MixerScale from './MixerScale.svelte';
  import { faderMarks, meterMarks } from './scaleMarks';

  interface Props {
    source: Source;
    audio: SourceAudio;
  }

  let { source, audio }: Props = $props();
  const VOLUME_DECIMALS = 1;
  const channels = $derived(levels[source.id]);
  const clipping = $derived((channels ?? []).some((c) => zoneOf(c.inputPeakHold) === 'clip'));

  function update(change: Partial<SourceAudio>) {
    return setSourceAudio(source.id, { ...audio, ...change });
  }
</script>

<section class="strip" aria-label={source.name}>
  <header>
    <Icon icon={sourceIcon(source.kind)} />
    <h3>{source.name}</h3>
    <NumberField
      value={Number(audio.volumeDb.toFixed(VOLUME_DECIMALS))}
      label={t('mixer.level', { name: source.name })}
      min={FADER_MIN_DB}
      max={VOLUME_MAX_DB}
      decimals={VOLUME_DECIMALS}
      suffix={t('units.db')}
      onchange={(volumeDb) => update({ volumeDb })}
    />
    <MuteButton muted={audio.muted} onchange={(muted) => update({ muted })} />
    <MixerButton
      icon={Settings2}
      label={t('audio.title')}
      onclick={() => openView(View.AdvancedAudio)}
    />
  </header>
  <span class="sides" aria-hidden="true">
    <span>{t('mixer.left')}</span>
    <span>{t('mixer.right')}</span>
  </span>
  <Meter {channels} size={LARGE_METER} />
  <span class="clip" class:clipping title={t('mixer.clip')}></span>
  <div class="scale"><MixerScale marks={meterMarks()} /></div>
  <span class="speaker"><Icon icon={Volume2} /></span>
  <Fader
    volumeDb={audio.volumeDb}
    name={source.name}
    onchange={(volumeDb) => update({ volumeDb })}
  />
  <div class="scale"><MixerScale marks={faderMarks(t('mixer.noSignal'))} /></div>
</section>

<style>
  .strip {
    --mixer-button: 32px;

    display: grid;
    grid-template-columns: 48px minmax(0, 1fr) 20px;
    column-gap: var(--space-sm);
    align-items: center;
    padding: var(--space-sm) var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  header {
    display: flex;
    grid-column: 1 / -1;
    align-items: center;
    gap: var(--space-sm);
    margin-bottom: var(--space-lg);
    color: var(--color-text-secondary);
  }

  header > :global(.number) {
    width: 88px;
  }

  h3 {
    flex: 1;
    margin: 0;
    color: var(--color-text-primary);
    font: var(--text-heading);
  }

  .sides {
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--color-text-tertiary);
    font: 400 10px/12px var(--font-mono);
  }

  .scale {
    grid-column: 2;
    margin-top: var(--space-sm);
  }

  .speaker {
    grid-column: 1;
    color: var(--color-text-tertiary);
  }

  .speaker,
  .strip > :global(input) {
    margin-top: var(--space-md);
  }

  .clip {
    height: 30px;
    border: 1px solid var(--color-border-default);
    border-radius: 4px;
    background: var(--color-bg-overlay);
  }

  .clip.clipping {
    border-color: var(--color-live-default);
    background: var(--color-live-default);
  }
</style>
