<script lang="ts">
  import type { Snippet } from 'svelte';
  import { CircleHelp } from '@lucide/svelte';
  import Icon from './Icon.svelte';
  import { clickOutside } from './clickOutside';

  interface Props {
    label: string;
    children: Snippet;
  }

  let { label, children }: Props = $props();
  let open = $state(false);

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') open = false;
  }
</script>

<svelte:window {onkeydown} />

<span class="help" use:clickOutside={() => (open = false)}>
  <button class="trigger" aria-label={label} aria-expanded={open} onclick={() => (open = !open)}>
    <Icon icon={CircleHelp} size={14} />
  </button>
  {#if open}
    <span class="popover" role="dialog" aria-label={label}>{@render children()}</span>
  {/if}
</span>

<style>
  .help {
    position: relative;
    display: inline-flex;
  }

  .trigger {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
  }

  .trigger:hover,
  .trigger[aria-expanded='true'] {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .popover {
    position: absolute;
    top: calc(100% + var(--space-xs));
    left: 0;
    z-index: 20;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    width: max-content;
    max-width: 360px;
    padding: var(--space-md);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
    font: var(--text-label);
    text-transform: none;
  }
</style>
