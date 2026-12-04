<script lang="ts">
  import { Info } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';

  interface Props {
    label: string;
    hint?: string;
    checked: boolean;
    onchange: (checked: boolean) => void;
  }

  let { label, hint, checked, onchange }: Props = $props();
</script>

<div class="row">
  <span class="label">{label}</span>
  {#if hint}
    <Tooltip text={label} {hint} placement={TooltipPlacement.Below}>
      <span class="info"><Icon icon={Info} size={12} /></span>
    </Tooltip>
  {/if}
  <Toggle {checked} {label} {onchange} />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-height: 24px;
    color: var(--color-text-secondary);
    font: var(--text-body);
  }

  .label {
    flex: 1;
  }

  .info {
    display: inline-flex;
    color: var(--color-text-tertiary);
  }
</style>
