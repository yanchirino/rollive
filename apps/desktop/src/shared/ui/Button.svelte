<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    variant?: 'primary' | 'secondary' | 'ghost' | 'accent-subtle' | 'live';
    disabled?: boolean;
    pressed?: boolean;
    ariaLabel?: string;
    type?: 'button' | 'submit';
    onclick?: () => void;
    children: Snippet;
  }

  let {
    variant = 'secondary',
    disabled = false,
    pressed,
    ariaLabel,
    type = 'button',
    onclick,
    children,
  }: Props = $props();
</script>

<button
  class="btn {variant}"
  class:pressed
  {type}
  {disabled}
  aria-pressed={pressed}
  aria-label={ariaLabel}
  {onclick}
>
  {@render children()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    height: 32px;
    padding: 0 var(--space-lg);
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    font: var(--text-heading);
    font-size: 13px;
    cursor: pointer;
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .pressed {
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color-accent-default) 60%, transparent);
  }

  .primary {
    background: var(--color-accent-default);
    color: var(--color-text-on-accent);
  }

  .primary:hover:not(:disabled) {
    background: var(--color-accent-hover);
  }

  .live {
    background: var(--color-live-default);
    color: var(--color-text-on-accent);
  }

  .secondary {
    background: var(--color-bg-overlay);
    border-color: var(--color-border-default);
  }

  .ghost {
    background: none;
    border-color: var(--color-border-default);
    color: var(--color-text-secondary);
  }

  .secondary:hover:not(:disabled),
  .ghost:hover:not(:disabled) {
    background: var(--color-bg-hover);
  }

  .accent-subtle {
    background: var(--color-accent-subtle);
    border-color: color-mix(in srgb, var(--color-accent-default) 50%, transparent);
    color: var(--color-accent-default);
  }
</style>
