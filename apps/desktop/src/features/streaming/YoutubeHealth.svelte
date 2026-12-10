<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import { broadcast, refreshHealth } from './broadcastStore.svelte';
  import { HEALTH_POLL_MS } from './HEALTH_POLL_MS';

  const health = $derived(broadcast.health);

  $effect(() => {
    const poll = () => void refreshHealth().catch(() => undefined);
    poll();
    const timer = setInterval(poll, HEALTH_POLL_MS);
    return () => clearInterval(timer);
  });
</script>

{#if health}
  <span class="line">
    <span class="dot" data-health={health.health}></span>
    {#if health.health === 'noData'}
      {t('yt.health.noData')}
    {:else}
      {t(`yt.health.${health.health}`)}{#if health.viewers !== null}
        &nbsp;· {t('yt.viewers', { count: String(health.viewers) })}{/if}
    {/if}
  </span>
  {#each health.issues as issue (issue.reason)}
    <div class="issue" class:error={issue.severity === 'error'}>
      <strong>{issue.reason}</strong>
      <span>{issue.description}</span>
    </div>
  {/each}
{/if}

<style>
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding-left: 28px;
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

  .issue {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-md);
    background: var(--color-warning-subtle);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .issue strong {
    color: var(--color-warning-default);
  }

  .issue.error {
    background: var(--color-live-subtle);
  }

  .issue.error strong {
    color: var(--color-live-default);
  }
</style>
