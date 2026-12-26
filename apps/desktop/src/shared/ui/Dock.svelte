<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import { Plus } from '@lucide/svelte';
  import Icon from './Icon.svelte';
  import Tooltip from './Tooltip.svelte';

  interface Props {
    title: string;
    /** Shown after the title and never cut short. */
    detail?: string;
    icon: LucideIcon;
    actionIcon?: LucideIcon;
    actionLabel?: string;
    onaction?: () => void;
    /** Stands in for the content while there is none. */
    placeholder?: string;
    /** Controls before the action. */
    controls?: Snippet;
    children: Snippet;
  }

  let {
    title,
    detail,
    icon,
    actionIcon = Plus,
    actionLabel,
    onaction,
    placeholder,
    controls,
    children,
  }: Props = $props();
</script>

<section class="dock" aria-label={title}>
  <header>
    <Icon {icon} size={14} />
    <h2>
      <span class="title">{title}</span>
      {#if detail}<span class="detail">· {detail}</span>{/if}
    </h2>
    {@render controls?.()}
    {#if onaction}
      <Tooltip text={actionLabel ?? title}>
        <button class="add" aria-label={actionLabel} onclick={onaction}>
          <Icon icon={actionIcon} />
        </button>
      </Tooltip>
    {/if}
  </header>
  <div class="body">
    {#if placeholder}
      <p><Icon {icon} size={18} />{placeholder}</p>
    {:else}
      {@render children()}
    {/if}
  </div>
</section>

<style>
  .dock {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-lg);
    background: var(--color-bg-surface);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 40px;
    padding: 0 var(--space-md) 0 var(--space-lg);
    color: var(--color-text-secondary);
  }

  h2 {
    display: flex;
    flex: 1;
    gap: 4px;
    min-width: 0;
    margin: 0;
    font: var(--text-caption);
    white-space: nowrap;
  }

  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    text-transform: uppercase;
  }

  .add {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .add:hover {
    background: var(--color-bg-hover);
  }

  p {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    height: 100%;
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-label);
  }

  .body {
    flex: 1;
    min-height: 0;
    padding: 0 var(--space-md) var(--space-md);
    overflow: auto;
  }
</style>
