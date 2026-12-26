<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';

  interface Props {
    icon: LucideIcon;
    label: string;
    pressed?: boolean;
    tone?: 'accent' | 'live';
    placement?: TooltipPlacement;
    onclick: () => void;
  }

  let {
    icon,
    label,
    pressed,
    tone = 'accent',
    placement = TooltipPlacement.Left,
    onclick,
  }: Props = $props();
</script>

<Tooltip text={label} {placement}>
  <button class={tone} aria-label={label} aria-pressed={pressed} {onclick}>
    <Icon {icon} size={14} />
  </button>
</Tooltip>

<style>
  button {
    display: grid;
    place-items: center;
    width: var(--mixer-button, 28px);
    height: var(--mixer-button, 28px);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-overlay);
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  button:hover {
    background: var(--color-bg-hover);
  }

  .live[aria-pressed='true'] {
    border-color: var(--color-live-default);
    background: var(--color-live-subtle);
    color: var(--color-live-default);
  }

  .accent[aria-pressed='true'] {
    border-color: var(--color-accent-default);
    color: var(--color-accent-default);
  }
</style>
