<script lang="ts">
  import Range from '$src/shared/ui/Range.svelte';
  import { operate } from '$src/shared/ipc/operate';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MediaStatus } from '$src/shared/bindings/MediaStatus';

  interface Props {
    status: MediaStatus;
  }

  let { status }: Props = $props();
  let dragging = $state<number | null>(null);
  const duration = $derived(status.durationMs ?? 0);
  const shown = $derived(dragging ?? Math.min(status.positionMs, duration));

  async function seek(ms: number) {
    dragging = null;
    await operate('media_seek', { source: status.source, ms });
  }
</script>

<Range
  value={shown}
  min={0}
  max={duration}
  disabled={status.durationMs === null}
  label={t('playback.position')}
  oninput={(ms) => (dragging = ms)}
  onchange={seek}
/>
