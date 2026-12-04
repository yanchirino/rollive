<script lang="ts">
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="groups">{@render children()}</div>

<style>
  /* Columns rather than a grid, so a short group never leaves a gap beside a tall one. */
  .groups {
    columns: 2;
    column-gap: var(--space-lg);
  }

  .groups > :global(*) {
    break-inside: avoid;
    margin-bottom: var(--space-lg);
  }
</style>
