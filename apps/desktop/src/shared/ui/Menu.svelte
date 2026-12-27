<script lang="ts">
  import { Ellipsis } from '@lucide/svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from './Icon.svelte';
  import MenuList from './MenuList.svelte';
  import type { MenuItem } from './MenuItem';
  import { clickOutside } from './clickOutside';
  import { popover } from './popover';

  interface Props {
    label: string;
    items: readonly MenuItem[];
    icon?: LucideIcon;
    /** Shows the label next to the icon, as a button. */
    labelled?: boolean;
  }

  let { label, items, icon = Ellipsis, labelled = false }: Props = $props();
  let open = $state(false);

  function choose(item: MenuItem) {
    open = false;
    item.onselect?.();
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') open = false;
  }
</script>

<svelte:window {onkeydown} />

<div use:clickOutside={() => (open = false)}>
  <button
    class="trigger"
    class:labelled
    aria-label={label}
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon {icon} size={14} />{#if labelled}{label}{/if}
  </button>
  {#if open}
    <div use:popover class:scrolls={!items.some((item) => item.children)}>
      <MenuList {items} {label} onchoose={choose} />
    </div>
  {/if}
</div>

<style>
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

  .trigger.labelled {
    display: inline-flex;
    gap: var(--space-xs);
    width: auto;
    height: 28px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    color: var(--color-text-primary);
    font: var(--text-label);
  }

  .trigger:hover,
  .trigger[aria-expanded='true'] {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .scrolls > :global(.menu) {
    max-height: min(320px, 100vh - 2 * var(--space-sm));
    overflow-y: auto;
  }
</style>
