<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    tone?: 'neutral' | 'live' | 'success' | 'warning' | 'accent';
    children: Snippet;
  }

  let { tone = 'neutral', children }: Props = $props();
</script>

<span class="badge {tone}">{@render children()}</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    height: 18px;
    padding: 0 var(--space-sm);
    border-radius: var(--radius-full);
    font: var(--text-micro);
    text-transform: uppercase;
  }

  .neutral {
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
  }

  .live {
    background: var(--color-live-subtle);
    color: var(--color-live-default);
  }

  .success {
    background: var(--color-success-subtle);
    color: var(--color-success-default);
  }

  .warning {
    background: var(--color-warning-subtle);
    color: var(--color-warning-default);
  }

  .accent {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }
</style>
