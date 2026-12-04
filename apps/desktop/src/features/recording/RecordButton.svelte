<script lang="ts">
  import { BookmarkPlus, Pause, Play } from '@lucide/svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { now } from '$src/shared/time/clock';
  import { elapsed } from '$src/shared/time/elapsed';
  import { stats } from '../stats/statsStore.svelte';
  import SlowDiskBadge from './SlowDiskBadge.svelte';
  import {
    addMarker,
    recording,
    setPaused,
    startRecording,
    stopRecording,
  } from './recordingStore.svelte';

  interface Props {
    disabled: boolean;
  }

  let { disabled }: Props = $props();
</script>

{#if recording.active}
  <IconButton
    icon={recording.paused ? Play : Pause}
    label={recording.paused ? t('rec.resume') : t('rec.pause')}
    onclick={() => setPaused(!recording.paused)}
  />
  <IconButton icon={BookmarkPlus} label={t('rec.marker')} onclick={addMarker} />
  <Tooltip text={t('rec.stop')}>
    <button class="rec live" aria-label={t('rec.stop')} onclick={stopRecording}>
      <span class="dot"></span>{t('rec.badge', {
        time: elapsed(recording.startedAt ?? now(), now()),
      })}
    </button>
  </Tooltip>
  {#if stats.slowDisk}<SlowDiskBadge />{/if}
{:else}
  <button class="rec" {disabled} onclick={startRecording}>
    <span class="dot"></span>{t('rec.start')}
  </button>
{/if}

<style>
  .rec {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    height: 28px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    font: var(--text-label);
    font-weight: 600;
    cursor: pointer;
  }

  .rec:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .rec.live {
    border-color: color-mix(in srgb, var(--color-live-default) 60%, transparent);
    background: var(--color-live-subtle);
    color: var(--color-live-default);
    font: var(--text-mono);
    font-weight: 600;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--color-live-default);
  }
</style>
