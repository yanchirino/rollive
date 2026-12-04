<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MediaStatus } from '$src/shared/bindings/MediaStatus';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';

  interface Props {
    status: MediaStatus;
  }

  let { status }: Props = $props();
  let dragging = $state<number | null>(null);
  const duration = $derived(status.durationMs ?? 0);
  const shown = $derived(dragging ?? Math.min(status.positionMs, duration));

  async function seek(ms: number) {
    dragging = null;
    await call(Command.MediaSeek, { source: status.source, ms });
  }
</script>

<input
  type="range"
  min="0"
  max={duration}
  value={shown}
  disabled={status.durationMs === null}
  aria-label={t('playback.position')}
  oninput={(e) => (dragging = Number(e.currentTarget.value))}
  onchange={(e) => seek(Number(e.currentTarget.value))}
/>

<style>
  input {
    flex: 1;
    min-width: 0;
    accent-color: var(--color-accent-default);
  }

  input:disabled {
    opacity: 0.4;
  }
</style>
