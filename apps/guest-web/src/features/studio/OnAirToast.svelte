<script lang="ts">
  import type { MessageKey } from '$src/shared/i18n/types';
  import { t } from '$src/shared/i18n/translator';
  import { onAir } from '../session/onAir.svelte';
  import { TOAST_MS } from './TOAST_MS';

  let shown = $state<MessageKey | null>(null);
  let was = { live: onAir.live, recording: onAir.recording };

  $effect(() => {
    const { live, recording } = onAir;
    const started: MessageKey | null =
      live && !was.live
        ? 'onAir.startedLive'
        : recording && !was.recording
          ? 'onAir.startedRecording'
          : null;
    was = { live, recording };
    if (!started) return;
    shown = started;
    const timer = setTimeout(() => (shown = null), TOAST_MS);
    return () => clearTimeout(timer);
  });
</script>

{#if shown}<p class="toast" role="status">{t(shown)}</p>{/if}

<style>
  .toast {
    position: absolute;
    top: var(--space-lg);
    left: 50%;
    display: flex;
    align-items: center;
    gap: var(--space-md);
    margin: 0;
    padding: var(--space-md) var(--space-xl) var(--space-md) var(--space-lg);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-full);
    background: var(--color-bg-raised);
    font: var(--text-body-strong);
    transform: translateX(-50%);
  }

  .toast::before {
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: var(--color-live-default);
    content: '';
  }
</style>
