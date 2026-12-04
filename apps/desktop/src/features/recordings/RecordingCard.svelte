<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import Badge from '$src/shared/ui/Badge.svelte';
  import { locale, t } from '$src/shared/i18n/translator.svelte';
  import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
  import { elapsed } from '$src/shared/time/elapsed';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { formatDate } from './formatDate';
  import { thumbnailOf } from './recordingsStore.svelte';

  interface Props {
    info: RecordingInfo;
    selected: boolean;
    onselect: () => void;
  }

  let { info, selected, onselect }: Props = $props();
  let thumbnail = $state<string>();

  $effect(() => {
    thumbnailOf(info)
      .then((path) => (thumbnail = convertFileSrc(path)))
      .catch(() => (thumbnail = undefined));
  });
</script>

<button class="card" class:selected onclick={onselect}>
  <span class="thumb" style:background-image={thumbnail ? `url("${thumbnail}")` : undefined}>
    {#if info.recovered}<span class="tag">
        <Badge tone="warning">{t('recs.recovered')}</Badge>
      </span>{:else if info.replay}<span class="tag">
        <Badge tone="accent">{t('recs.replay')}</Badge>
      </span>{/if}
    <span class="time">{elapsed(0, info.durationMs)}</span>
  </span>
  <span class="name">{info.name}</span>
  <span class="meta">
    {t('recs.meta', {
      date: formatDate(info.modifiedMs, locale()),
      duration: elapsed(0, info.durationMs),
      size: formatBytes(info.sizeBytes),
    })}
  </span>
</button>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: var(--space-sm);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
    text-align: left;
    cursor: pointer;
  }

  .card.selected {
    border-color: color-mix(in srgb, var(--color-accent-default) 60%, transparent);
  }

  .thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-md);
    background: var(--color-bg-raised) center / cover no-repeat;
  }

  .tag {
    position: absolute;
    top: var(--space-sm);
    left: var(--space-sm);
  }

  .time {
    position: absolute;
    right: var(--space-sm);
    bottom: var(--space-sm);
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    background: var(--color-bg-canvas);
    font: var(--text-mono-small);
  }

  .name {
    font: var(--text-body-strong);
  }

  .meta {
    font: var(--text-mono-small);
    color: var(--color-text-tertiary);
  }
</style>
