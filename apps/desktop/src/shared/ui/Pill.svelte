<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<span class="pill">{@render children()}</span>

<style>
  .pill {
    display: inline-flex;
    align-items: center;
    max-width: 160px;
    height: 22px;
    padding: 0 var(--space-sm);
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    font: var(--text-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
