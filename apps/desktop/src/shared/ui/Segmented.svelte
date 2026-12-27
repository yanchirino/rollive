<script lang="ts" generics="T extends string">
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from './Icon.svelte';

  interface Props {
    options: readonly { value: T; label: string; icon?: LucideIcon }[];
    value: T | null;
    label: string;
    accent?: boolean;
    disabled?: boolean;
    onchange?: (value: T) => void;
  }

  let {
    options,
    value = $bindable(),
    label,
    accent = false,
    disabled = false,
    onchange,
  }: Props = $props();

  function select(next: T) {
    value = next;
    onchange?.(next);
  }
</script>

<div
  class="seg"
  class:accent
  class:disabled
  role="radiogroup"
  aria-label={label}
  aria-disabled={disabled}
>
  {#each options as option (option.value)}
    <button
      role="radio"
      aria-checked={option.value === value}
      class:on={option.value === value}
      {disabled}
      onclick={() => select(option.value)}
    >
      {#if option.icon}<Icon icon={option.icon} size={14} />{/if}
      {option.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    max-width: 100%;
    padding: 3px;
    gap: 2px;
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
  }

  button {
    display: inline-flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: center;
    gap: 6px;
    width: 64px;
    min-width: max-content;
    height: 22px;
    padding: 0 var(--space-sm);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    font: var(--text-label);
    white-space: nowrap;
    cursor: pointer;
  }

  .accent button {
    height: 26px;
  }

  .disabled {
    opacity: 0.4;
  }

  button:disabled {
    cursor: default;
  }

  button:hover:not(.on, :disabled) {
    color: var(--color-text-secondary);
  }

  .on {
    background: var(--color-bg-overlay);
    color: var(--color-text-primary);
    font-weight: 600;
  }

  .accent .on {
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color-accent-default) 45%, transparent);
  }
</style>
