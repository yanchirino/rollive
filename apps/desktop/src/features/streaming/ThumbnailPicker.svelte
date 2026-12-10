<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { ImagePlus, RefreshCw, X } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import IconButton from '$src/shared/ui/IconButton.svelte';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { operate } from '$src/shared/ipc/operate';
  import type { Thumbnail } from '$src/shared/bindings/Thumbnail';
  import { THUMBNAIL_EXTENSIONS } from './THUMBNAIL_EXTENSIONS';

  interface Props {
    path: string | null;
    /** YouTube refused it because the channel is not verified. */
    refused: boolean;
    onchange: (path: string | null) => void;
  }

  let { path, refused, onchange }: Props = $props();
  let chosen = $state<Thumbnail | null>(null);
  let rejected = $state<Thumbnail | null>(null);

  $effect(() => {
    chosen = null;
    if (path) void operate('inspect_thumbnail', { path }).then((found) => (chosen = found));
  });

  async function pick() {
    const file = await open({
      multiple: false,
      directory: false,
      filters: [{ name: t('yt.thumbnail'), extensions: [...THUMBNAIL_EXTENSIONS] }],
    });
    if (typeof file !== 'string') return;
    const checked = await operate('inspect_thumbnail', { path: file });
    rejected = checked.issue ? checked : null;
    if (!checked.issue) onchange(file);
  }

  function remove() {
    rejected = null;
    onchange(null);
  }

  const size = (image: Thumbnail) => `${image.width} × ${image.height}`;

  function problem(image: Thumbnail): string {
    switch (image.issue) {
      case 'tooHeavy':
        return `${formatBytes(image.bytes)} · ${t('yt.thumbnail.limits')}`;
      case 'tooSmall':
      case 'notWidescreen':
        return `${size(image)} · ${t('yt.thumbnail.limits')}`;
      default:
        return t('yt.thumbnail.format');
    }
  }

  const error = $derived(rejected ? problem(rejected) : refused ? t('yt.thumbnail.refused') : null);
</script>

<div class="thumbnail">
  <span class="label">{t('yt.thumbnail')}</span>
  {#if path}
    <div class="frame">
      <img src={convertFileSrc(path)} alt={t('yt.thumbnail')} />
      <div class="actions">
        <IconButton icon={RefreshCw} label={t('yt.thumbnail.replace')} onclick={pick} />
        <IconButton icon={X} label={t('yt.thumbnail.remove')} onclick={remove} />
      </div>
    </div>
  {:else}
    <button type="button" class="frame empty" class:error={!!error} onclick={pick}>
      <Icon icon={ImagePlus} />
      {t('yt.thumbnail.choose')}
    </button>
  {/if}
  {#if error}
    <span class="message" role="alert">{error}</span>
  {:else if path && chosen && !chosen.issue}
    <span class="meta">{size(chosen)} · {formatBytes(chosen.bytes)}</span>
  {/if}
</div>

<style>
  .thumbnail {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    margin-top: var(--space-xs);
  }

  .label {
    color: var(--color-text-secondary);
    font: var(--text-caption);
  }

  .frame {
    position: relative;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border-radius: var(--radius-sm);
  }

  .frame img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .actions {
    position: absolute;
    top: var(--space-xs);
    right: var(--space-xs);
    display: flex;
    gap: var(--space-xs);
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-xs);
    width: 100%;
    border: 1px dashed var(--color-border-strong);
    background: var(--color-bg-canvas);
    color: var(--color-text-secondary);
    font: var(--text-caption);
    cursor: pointer;
  }

  .empty.error {
    border-color: var(--color-live-default);
  }

  .message {
    color: var(--color-live-default);
    font: var(--text-caption);
  }

  .meta {
    color: var(--color-text-tertiary);
    font: var(--text-caption);
  }
</style>
