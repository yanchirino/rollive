<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    children: Snippet;
  }

  let { label, children }: Props = $props();
</script>

<div class="popover" role="menu" aria-label={label}>
  {@render children()}
</div>

<style>
  .popover {
    position: absolute;
    bottom: calc(100% + var(--space-lg));
    left: 50%;
    z-index: 5;
    min-width: 240px;
    padding: var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-lg);
    background: var(--color-bg-raised);
    transform: translateX(-50%);
  }
</style>
