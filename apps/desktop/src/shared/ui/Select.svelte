<script lang="ts" generics="T extends string | number">
  import { ChevronDown } from '@lucide/svelte';
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from './Icon.svelte';

  interface Props {
    value: T;
    label: string;
    options: readonly { value: T; label: string; separatorBefore?: boolean }[];
    /** Shown before the chosen option. */
    icon?: LucideIcon;
    disabled?: boolean;
    onchange?: (value: T) => void;
  }

  let { value = $bindable(), label, options, icon, disabled = false, onchange }: Props = $props();
</script>

<span class="field" class:labelled={icon}>
  {#if icon}<span class="lead"><Icon {icon} size={14} /></span>{/if}
  <select
    class="select"
    aria-label={label}
    {disabled}
    bind:value
    onchange={() => onchange?.(value)}
  >
    {#each options as option (option.value)}
      {#if option.separatorBefore}<option disabled aria-hidden="true">──────────</option>{/if}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
  <span class="chevron"><Icon icon={ChevronDown} size={14} /></span>
</span>

<style>
  .field {
    position: relative;
    display: inline-flex;
    min-width: 0;
  }

  .lead,
  .chevron {
    position: absolute;
    top: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    color: var(--color-text-tertiary);
    pointer-events: none;
  }

  .lead {
    left: 10px;
  }

  .chevron {
    right: 10px;
  }

  .select {
    width: 100%;
    height: 32px;
    padding: 0 30px 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-body);
    text-overflow: ellipsis;
    appearance: none;
  }

  .labelled .select {
    padding-left: 30px;
  }
</style>
