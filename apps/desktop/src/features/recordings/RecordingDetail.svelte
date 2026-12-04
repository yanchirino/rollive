<script lang="ts">
  import { MS_PER_SECOND } from '$src/shared/units/units';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { ask, save } from '@tauri-apps/plugin-dialog';
  import { revealItemInDir } from '@tauri-apps/plugin-opener';
  import { Bookmark, Download, FolderOpen, Trash2 } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { locale, t } from '$src/shared/i18n/translator.svelte';
  import type { RecordingInfo } from '$src/shared/bindings/RecordingInfo';
  import { elapsed } from '$src/shared/time/elapsed';
  import { resolution } from '../setups/resolution';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { formatDate } from './formatDate';
  import { deleteRecording, exportRecording } from './recordingsStore.svelte';

  interface Props {
    info: RecordingInfo;
  }

  let { info }: Props = $props();
  let player = $state<HTMLVideoElement>();
  const MP4_EXTENSION = 'mp4';

  function seek(ms: number) {
    if (player) player.currentTime = ms / MS_PER_SECOND;
  }

  async function exportFile() {
    const destination = await save({
      defaultPath: `${info.name}.${MP4_EXTENSION}`,
      filters: [{ name: MP4_EXTENSION, extensions: [MP4_EXTENSION] }],
    });
    if (destination) await exportRecording(info, destination);
  }

  async function remove() {
    const confirmed = await ask(t('recs.deleteConfirm', { name: info.name }), {
      kind: 'warning',
      okLabel: t('recs.delete'),
      cancelLabel: t('common.cancel'),
    });
    if (confirmed) await deleteRecording(info);
  }
</script>

<section class="detail">
  <!-- svelte-ignore a11y_media_has_caption -->
  <video bind:this={player} src={convertFileSrc(info.path)} controls></video>
  <h2>{info.name}</h2>
  <p class="meta">
    {formatDate(info.modifiedMs, locale())} · {elapsed(0, info.durationMs)} · {t('recs.details', {
      resolution: resolution(info.width, info.height),
      fps: Math.round(info.fps),
      codec: info.codec.toUpperCase(),
      size: formatBytes(info.sizeBytes),
    })}
  </p>
  {#if info.markers.length > 0}
    <h3>{t('recs.markers')}</h3>
    <ul>
      {#each info.markers as marker (marker.atMs)}
        <li>
          <button class="marker" onclick={() => seek(marker.atMs)}>
            <Icon icon={Bookmark} size={12} />
            <span class="at">{elapsed(0, marker.atMs)}</span>{marker.title}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if info.isoTracks.length > 0}
    <h3>{t('recs.iso')}</h3>
    <ul>
      {#each info.isoTracks as track (track)}<li class="track">{track}</li>{/each}
    </ul>
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={remove}><Icon icon={Trash2} />{t('recs.delete')}</Button>
    <Button onclick={() => revealItemInDir(info.folder ?? info.path)}>
      <Icon icon={FolderOpen} />{t('recs.reveal')}
    </Button>
    <Button variant="primary" onclick={exportFile}>
      <Icon icon={Download} />{t('recs.export')}
    </Button>
  </div>
</section>

<style>
  .detail {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-xl);
    border-left: 1px solid var(--color-border-subtle);
    overflow: auto;
  }

  video {
    width: 100%;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-lg);
    background: var(--color-bg-canvas);
  }

  h2 {
    margin: var(--space-md) 0 0;
    font: var(--text-heading);
    font-size: 16px;
  }

  h3 {
    margin: var(--space-lg) 0 0;
    font: var(--text-caption);
    color: var(--color-text-tertiary);
    text-transform: uppercase;
  }

  .meta,
  .at {
    margin: 0;
    font: var(--text-mono-small);
    color: var(--color-text-tertiary);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .marker {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
  }

  .at {
    color: var(--color-accent-default);
  }

  .track {
    font: var(--text-body);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-sm);
    margin-top: auto;
    padding-top: var(--space-lg);
  }
</style>
