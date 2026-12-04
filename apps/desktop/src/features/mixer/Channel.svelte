<script lang="ts">
  import { Headphones, Volume2, VolumeX } from '@lucide/svelte';
  import { onDestroy } from 'svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import type { MenuItem } from '$src/shared/ui/MenuItem';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { ThrottledValue } from '$src/shared/time/ThrottledValue.svelte';
  import type { Source } from '$src/shared/bindings/Source';
  import type { SourceAudio } from '$src/shared/bindings/SourceAudio';
  import { sourceIcon } from '../sources/sourceIcon';
  import { setSourceAudio } from '../setups/setupStore.svelte';
  import Meter from './Meter.svelte';
  import { dbToFader, faderToDb } from './faderScale';
  import { levels } from './levels.svelte';
  import { METER_TEXT_INTERVAL_MS } from './METER_TEXT_INTERVAL_MS';

  interface Props {
    source: Source;
    audio: SourceAudio;
    menu: MenuItem[];
  }

  let { source, audio, menu }: Props = $props();
  const FADER_STEP = 0.001;
  const meter = $derived(levels[source.id]);
  const peak = $derived(Math.max(...(meter ?? []).map((c) => c.peak), Number.NEGATIVE_INFINITY));
  const shownPeak = new ThrottledValue(Number.NEGATIVE_INFINITY, METER_TEXT_INTERVAL_MS);

  $effect(() => shownPeak.push(peak));
  onDestroy(shownPeak.cancel);

  function update(change: Partial<SourceAudio>) {
    return setSourceAudio(source.id, { ...audio, ...change });
  }
</script>

<div
  class="channel"
  role="group"
  aria-label={source.name}
  oncontextmenu={(e) => openContextMenu(e, menu)}
>
  <div class="head">
    <Icon icon={sourceIcon(source.kind)} size={14} />
    <span class="name">{source.name}</span>
    {#if audio.muted}
      <span class="db muted">{t('mixer.silence')}</span>
    {:else}
      <span class="db">
        {Number.isFinite(shownPeak.current)
          ? t('mixer.db', { value: shownPeak.current.toFixed(1) })
          : t('mixer.silence')}
      </span>
    {/if}
    <Menu label={t('sources.menu')} items={menu} />
  </div>
  <div class="body">
    <div class="track">
      <Meter channels={audio.muted ? undefined : meter} />
      <input
        class="fader"
        type="range"
        min="0"
        max="1"
        step={FADER_STEP}
        value={dbToFader(audio.volumeDb)}
        aria-label={t('mixer.volume', { name: source.name })}
        aria-valuetext={t('mixer.db', { value: audio.volumeDb.toFixed(1) })}
        onchange={(e) => update({ volumeDb: faderToDb(Number(e.currentTarget.value)) })}
      />
    </div>
    <Tooltip text={t('mixer.mute')} placement={TooltipPlacement.Left}>
      <button
        class="btn"
        class:active={audio.muted}
        aria-label={t('mixer.mute')}
        aria-pressed={audio.muted}
        onclick={() => update({ muted: !audio.muted })}
      >
        <Icon icon={audio.muted ? VolumeX : Volume2} size={14} />
      </button>
    </Tooltip>
    <Tooltip text={t('mixer.monitor')} placement={TooltipPlacement.Left}>
      <button
        class="btn"
        class:on={audio.monitoring !== 'off'}
        aria-label={t('mixer.monitor')}
        aria-pressed={audio.monitoring !== 'off'}
        onclick={() =>
          update({ monitoring: audio.monitoring === 'off' ? 'monitorAndOutput' : 'off' })}
      >
        <Icon icon={Headphones} size={14} />
      </button>
    </Tooltip>
  </div>
</div>

<style>
  .channel {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: var(--space-sm) 0;
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-secondary);
  }

  .name {
    flex: 1;
    font: var(--text-body-strong);
    color: var(--color-text-primary);
  }

  .db {
    font: var(--text-mono-small);
    color: var(--color-text-secondary);
  }

  .db.muted {
    color: var(--color-live-default);
  }

  .body {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .track {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 6px;
  }

  .fader {
    width: 100%;
    accent-color: var(--color-accent-default);
  }

  .btn {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .btn.active {
    border-color: var(--color-live-default);
    background: var(--color-live-subtle);
    color: var(--color-live-default);
  }

  .btn.on {
    border-color: var(--color-accent-default);
    color: var(--color-accent-default);
  }
</style>
