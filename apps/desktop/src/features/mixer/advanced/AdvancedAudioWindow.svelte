<script lang="ts">
  import { programScene } from '../../scenes/programScene';
  import Button from '$src/shared/ui/Button.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { setTrackNames } from '../../setups/setupStore.svelte';
  import { DEFAULT_SOURCE_AUDIO } from '../DEFAULT_SOURCE_AUDIO';
  import { hasAudio } from '../hasAudio';
  import { TRACK_COUNT } from '../TRACK_COUNT';
  import AdvancedAudioRow from './AdvancedAudioRow.svelte';
  import { AudioFilter } from './AudioFilter';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  let filter = $state<AudioFilter>(AudioFilter.Active);
  const tracks = Array.from({ length: TRACK_COUNT }, (_, i) => i);
  const filters = $derived([
    { value: AudioFilter.Active, label: t('audio.filter.active') },
    { value: AudioFilter.All, label: t('audio.filter.all') },
  ]);

  const sources = $derived.by(() => {
    const scene = programScene(setup.scenes);
    const active = new Set(scene?.items.map((item) => item.source));
    return setup.scenes.sources.filter(
      (s) => hasAudio(s.kind, s.id) && (filter === AudioFilter.All || active.has(s.id)),
    );
  });

  function rename(track: number, name: string) {
    const names = [...setup.audio.trackNames] as Setup['audio']['trackNames'];
    names[track] = name.trim();
    return setTrackNames(names);
  }
</script>

<Window title={t('audio.title')} {onclose}>
  <div class="table">
    <div class="head">
      <span>{t('audio.source')}</span>
      <span>{t('audio.level')}</span>
      <span>{t('audio.volume')}</span>
      <span>{t('audio.mono')}</span>
      <span>{t('audio.balance')}</span>
      <Tooltip text={t('audio.sync.hint')}><span>{t('audio.sync')}</span></Tooltip>
      <span>{t('audio.monitoring')}</span>
      <span>{t('audio.pushToTalk')}</span>
      <span>{t('audio.pushToMute')}</span>
      <span class="numbers">
        {#each tracks as track (track)}<span>{track + 1}</span>{/each}
      </span>
    </div>
    {#each sources as source (source.id)}
      <AdvancedAudioRow {source} audio={setup.audio.sources[source.id] ?? DEFAULT_SOURCE_AUDIO} />
    {/each}
  </div>
  <section class="names" aria-label={t('audio.tracks')}>
    <h3>{t('audio.tracks')}</h3>
    <div class="grid">
      {#each tracks as track (track)}
        <label class="track">
          <span>{track + 1}</span>
          <input
            value={setup.audio.trackNames[track]}
            placeholder={t('audio.track', { n: track + 1 })}
            aria-label={t('audio.track', { n: track + 1 })}
            onchange={(e) => rename(track, e.currentTarget.value)}
          />
        </label>
      {/each}
    </div>
  </section>
  {#snippet footer()}
    <span class="filter">
      <Select bind:value={filter} label={t('audio.filter')} options={filters} />
    </span>
    <Button onclick={onclose}>{t('common.close')}</Button>
  {/snippet}
</Window>

<style>
  .table {
    --audio-columns: minmax(160px, 1fr) 90px 84px 40px 120px 84px 168px 110px 110px 184px;

    overflow-x: auto;
  }

  /* Head and rows grow with their columns so the separators span the whole table. */
  .table > :global(*) {
    min-width: max-content;
  }

  .head {
    display: grid;
    grid-template-columns: var(--audio-columns);
    gap: var(--space-md);
    padding: var(--space-sm) var(--space-md);
    border-bottom: 1px solid var(--color-border-subtle);
    color: var(--color-text-tertiary);
    font: var(--text-label);
    text-transform: uppercase;
  }

  .filter {
    margin-right: auto;
  }

  .numbers {
    display: flex;
    justify-content: space-between;
    font: var(--text-mono);
  }

  .names {
    margin-top: var(--space-lg);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  h3 {
    margin: 0 0 var(--space-md);
    font: var(--text-body-strong);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--space-sm);
  }

  .track {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: var(--space-sm);
    height: 32px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-secondary);
    font: var(--text-mono);
  }

  .track input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--color-text-primary);
    font: var(--text-body);
    outline: none;
  }
</style>
