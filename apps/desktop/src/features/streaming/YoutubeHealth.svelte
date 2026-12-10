<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { StreamHealth } from '$src/shared/bindings/StreamHealth';

  interface Props {
    health: StreamHealth;
  }

  let { health }: Props = $props();
</script>

<span class="line"><span class="dot" data-health={health}></span>{t(`yt.health.${health}`)}</span>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: var(--radius-full);
    background: var(--color-success-default);
  }

  .dot[data-health='ok'] {
    background: var(--color-warning-default);
  }

  .dot[data-health='bad'],
  .dot[data-health='noData'] {
    background: var(--color-live-default);
  }
</style>
