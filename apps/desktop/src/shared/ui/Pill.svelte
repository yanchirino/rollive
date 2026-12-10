<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from './Icon.svelte';

  interface Props {
    icon?: LucideIcon;
    children: Snippet;
  }

  let { icon, children }: Props = $props();
</script>

<span class="pill">
  {#if icon}<Icon {icon} size={10} />{/if}<span class="text">{@render children()}</span>
</span>

<style>
  .pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 160px;
    height: 18px;
    padding: 0 6px;
    border-radius: var(--radius-full);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    font: var(--text-micro);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
