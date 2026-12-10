<script lang="ts">
  import type { HealthIssue } from '$src/shared/bindings/HealthIssue';

  interface Props {
    issues: HealthIssue[];
  }

  let { issues }: Props = $props();
</script>

{#each issues as issue (issue.reason)}
  <div class="issue" class:error={issue.severity === 'error'}>
    <strong>{issue.reason}</strong>
    <span>{issue.description}</span>
  </div>
{/each}

<style>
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
