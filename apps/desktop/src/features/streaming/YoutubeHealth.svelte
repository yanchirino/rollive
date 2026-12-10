<script lang="ts">
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { HealthIssue } from '$src/shared/bindings/HealthIssue';
  import type { StreamHealth } from '$src/shared/bindings/StreamHealth';

  interface Props {
    health: StreamHealth;
    issues: HealthIssue[];
  }

  let { health, issues }: Props = $props();
</script>

<span class="line">
  <span class="dot" data-health={health}></span>{t(`yt.health.${health}`)}
</span>
{#each issues as issue (issue.reason)}
  <div class="issue" class:error={issue.severity === 'error'}>
    <strong>{issue.reason}</strong>
    <span>{issue.description}</span>
  </div>
{/each}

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
