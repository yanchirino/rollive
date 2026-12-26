<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from './Icon.svelte';
  import Tooltip from './Tooltip.svelte';
  import type { TooltipPlacement } from './TooltipPlacement';

  interface Props {
    icon: LucideIcon;
    label: string;
    /** Shown on hover instead of the label. */
    tooltip?: string;
    hint?: string;
    placement?: TooltipPlacement;
    tone?: 'default' | 'danger';
    submit?: boolean;
    disabled?: boolean;
    /** Marks a button whose feature is on. */
    active?: boolean;
    onclick?: (event: MouseEvent) => void;
  }

  let {
    icon,
    label,
    tooltip = label,
    hint,
    placement,
    tone = 'default',
    submit = false,
    disabled = false,
    active = false,
    onclick,
  }: Props = $props();
</script>

<Tooltip text={tooltip} {hint} {placement}>
  <button
    class="icon {tone}"
    class:active
    type={submit ? 'submit' : 'button'}
    aria-label={label}
    {disabled}
    {onclick}
  >
    <Icon {icon} />
  </button>
</Tooltip>

<style>
  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .danger {
    color: var(--color-live-default);
  }

  .active {
    border-color: var(--color-accent-default);
    background: var(--color-accent-subtle);
    color: var(--color-accent-default);
  }

  .icon:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .icon:hover:not(:disabled) {
    background: var(--color-bg-hover);
  }
</style>
