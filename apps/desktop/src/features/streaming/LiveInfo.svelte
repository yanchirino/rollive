<script lang="ts">
  import Badge from '$src/shared/ui/Badge.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { LiveStage } from '$src/shared/bindings/LiveStage';
  import type { LiveStatus } from '$src/shared/bindings/LiveStatus';

  interface Props {
    status: LiveStatus;
  }

  let { status }: Props = $props();
  const TONES: Record<LiveStage, 'neutral' | 'live' | 'warning'> = {
    offline: 'neutral',
    waiting: 'neutral',
    preview: 'warning',
    live: 'live',
    ended: 'neutral',
  };
</script>

<Badge tone={TONES[status.stage]}>{t(`live.stage.${status.stage}`)}</Badge>
{#if status.viewers !== null && status.stage === 'live'}
  <span class="viewers">{t('live.viewers', { count: String(status.viewers) })}</span>
{/if}

<style>
  .viewers {
    flex: none;
    color: var(--color-text-secondary);
    font: var(--text-caption);
    white-space: nowrap;
  }
</style>
