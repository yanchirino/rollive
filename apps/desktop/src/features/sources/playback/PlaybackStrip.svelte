<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SourceId } from '$src/shared/bindings/SourceId';
  import PlaybackButtons from './PlaybackButtons.svelte';
  import type { PlayableKind } from './PlayableKind';
  import SeekBar from './SeekBar.svelte';
  import { statusOf } from './mediaStatuses.svelte';
  import { playbackLabel } from './playbackLabel';

  interface Props {
    source: SourceId;
    kind: PlayableKind;
  }

  let { source, kind }: Props = $props();
  const status = $derived(statusOf(source));
</script>

<div class="strip" role="group" aria-label={t('playback.title')}>
  <PlaybackButtons {status} {kind} compact />
  {#if kind === 'media'}<SeekBar {status} />{:else}<span class="fill"></span>{/if}
  <span class="clock">
    {kind === 'slideshow'
      ? t('playback.slideOf', { position: playbackLabel(status, kind) })
      : playbackLabel(status, kind)}
  </span>
</div>

<style>
  .strip {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin-top: var(--space-sm);
    padding: var(--space-sm) var(--space-xs) 0;
    border-top: 1px solid var(--color-border-subtle);
  }

  .fill {
    flex: 1;
  }

  .clock {
    color: var(--color-text-primary);
    font: var(--text-mono-small);
    white-space: nowrap;
  }
</style>
