<script lang="ts">
  import Badge from '$src/shared/ui/Badge.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MediaState } from '$src/shared/bindings/MediaState';
  import type { SourceId } from '$src/shared/bindings/SourceId';
  import PlaybackButtons from './PlaybackButtons.svelte';
  import type { PlayableKind } from './PlayableKind';
  import SeekBar from './SeekBar.svelte';
  import { STATE_LABELS } from './STATE_LABELS';
  import { statusOf } from './mediaStatuses.svelte';
  import { playbackLabel } from './playbackLabel';

  interface Props {
    source: SourceId;
    kind: PlayableKind;
  }

  let { source, kind }: Props = $props();
  const status = $derived(statusOf(source));
  const TONES: Record<MediaState, 'accent' | 'neutral' | 'live' | 'warning'> = {
    playing: 'accent',
    paused: 'warning',
    stopped: 'neutral',
    ended: 'neutral',
    error: 'live',
  };
</script>

<section class="card" aria-label={t('playback.title')}>
  <div class="line">
    <span>{t('playback.state')}</span>
    <Badge tone={TONES[status.state]}>{t(STATE_LABELS[status.state])}</Badge>
  </div>
  <div class="line">
    <span>{t(kind === 'slideshow' ? 'playback.slideLabel' : 'playback.position')}</span>
    <span class="clock">{playbackLabel(status, kind)}</span>
  </div>
  {#if kind === 'media'}<SeekBar {status} />{/if}
  <div class="controls"><PlaybackButtons {status} {kind} /></div>
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    padding: var(--space-lg);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .clock {
    color: var(--color-text-primary);
    font: var(--text-mono);
  }

  .controls {
    display: flex;
    justify-content: center;
  }
</style>
