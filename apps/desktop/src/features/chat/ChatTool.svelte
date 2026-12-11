<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';

  interface Props {
    icon: LucideIcon;
    label: string;
    warning?: boolean;
    onclick: () => void;
  }

  let { icon, label, warning = false, onclick }: Props = $props();
</script>

<!-- The native tooltip keeps the busy chat readable where a styled one would cover lines. -->
<button class="tool" class:warning aria-label={label} title={label} {onclick}>
  <Icon {icon} size={14} />
</button>

<style>
  .tool {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
  }

  .tool:hover {
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
  }

  .warning {
    color: var(--color-warning-default);
  }
</style>
