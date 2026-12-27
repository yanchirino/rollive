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
    min-width: 220px;
    padding: 6px var(--space-xs);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    box-shadow: var(--shadow-menu);
  }

  .nested {
    position: absolute;
    top: -7px;
    left: calc(100% + var(--space-sm));
  }

  .nested:global(.flip) {
    right: calc(100% + var(--space-sm));
    left: auto;
  }

  .parent {
    position: relative;
    display: flex;
    flex-direction: column;
  }

  hr {
    margin: var(--space-xs);
    border: none;
    border-top: 1px solid var(--color-border-subtle);
  }

  .heading {
    padding: var(--space-xs) 10px;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    height: 28px;
    padding: 0 10px;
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
    background: var(--color-accent-subtle);
  }

  button :global(svg) {
    color: var(--color-text-tertiary);
  }

  [aria-checked='true'] :global(svg) {
    color: var(--color-accent-default);
  }

  .danger {
    color: var(--color-live-default);
  }
</style>
