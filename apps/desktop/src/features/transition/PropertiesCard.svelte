<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    heading?: Snippet;
    actions?: Snippet;
    children: Snippet;
  }

  let { title, heading, actions, children }: Props = $props();
</script>

<section class="card" aria-label={title}>
  <header>
    <h3>{title}{@render heading?.()}</h3>
    {@render actions?.()}
  </header>
  {@render children()}
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    padding: var(--space-xl);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    min-height: 28px;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: 0;
    color: var(--color-text-primary);
    font: var(--text-heading);
  }
</style>
