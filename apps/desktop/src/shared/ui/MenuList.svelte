<script lang="ts">
  import { Check, ChevronRight } from '@lucide/svelte';
  import Icon from './Icon.svelte';
  import MenuList from './MenuList.svelte';
  import type { MenuItem } from './MenuItem';

  interface Props {
    items: readonly MenuItem[];
    label?: string;
    onchoose: (item: MenuItem) => void;
    nested?: boolean;
  }

  let { items, label, onchoose, nested = false }: Props = $props();
  let open = $state<string | null>(null);

  function fitWindow(node: HTMLElement) {
    if (!nested) return;
    const rect = node.getBoundingClientRect();
    if (rect.right > window.innerWidth) node.classList.add('flip');
    const overflow = rect.bottom - window.innerHeight;
    if (overflow > 0) node.style.top = `${node.offsetTop - overflow}px`;
  }

  function role(item: MenuItem) {
    return item.checked === undefined ? 'menuitem' : 'menuitemcheckbox';
  }
</script>

<div class="menu" class:nested role="menu" use:fitWindow aria-label={label} tabindex="-1">
  {#each items as item (item.label)}
    {#if item.separated}<hr />{/if}
    {#if item.heading}<span class="heading">{item.heading}</span>{/if}
    {#if item.children}
      <div class="parent" role="none" onpointerenter={() => (open = item.label)}>
        <button
          role="menuitem"
          aria-haspopup="menu"
          aria-expanded={open === item.label}
          disabled={item.disabled}
          onclick={() => (open = item.label)}
        >
          {item.label}<Icon icon={ChevronRight} size={14} />
        </button>
        {#if open === item.label && !item.disabled}
          <MenuList items={item.children} label={item.label} {onchoose} nested />
        {/if}
      </div>
    {:else}
      <button
        role={role(item)}
        aria-checked={item.checked}
        class:danger={item.danger}
        disabled={item.disabled}
        onpointerenter={() => (open = null)}
        onclick={() => onchoose(item)}
      >
        {item.label}{#if item.checked}<Icon icon={Check} size={14} />{:else if item.icon}<Icon
            icon={item.icon}
            size={12}
          />{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    display: flex;
    flex-direction: column;
    min-width: 200px;
    padding: var(--space-xs);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-popover);
  }

  .nested {
    position: absolute;
    top: calc(-1 * var(--space-xs));
    left: 100%;
  }

  .nested:global(.flip) {
    right: 100%;
    left: auto;
  }

  .parent {
    position: relative;
    display: flex;
    flex-direction: column;
  }

  hr {
    width: 100%;
    margin: var(--space-xs) 0;
    border: none;
    border-top: 1px solid var(--color-border-subtle);
  }

  .heading {
    padding: var(--space-xs) var(--space-md);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    height: 30px;
    padding: 0 var(--space-md);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-primary);
    font: var(--text-body);
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  button:hover:not(:disabled),
  button[aria-expanded='true'] {
    background: var(--color-bg-hover);
  }

  .danger {
    color: var(--color-live-default);
  }
</style>
