<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    children: Snippet;
    /** Shown before the title, such as a service logo. */
    lead?: Snippet;
    /** Shown after the title, such as a help button. */
    aside?: Snippet;
  }

  let { title, children, lead, aside }: Props = $props();
</script>

<section class="group" aria-label={title}>
  <header>
    {@render lead?.()}
    <h3>{title}</h3>
    {@render aside?.()}
  </header>
  <div class="card">{@render children()}</div>
</section>

<style>
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  header {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  h3 {
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }
</style>
