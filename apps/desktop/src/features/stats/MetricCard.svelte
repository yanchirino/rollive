<script lang="ts">
  import type { LucideIcon } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Sparkline from '$src/shared/ui/Sparkline.svelte';

  interface Props {
    icon: LucideIcon;
    label: string;
    value: string;
    detail: string;
    history?: readonly number[];
  }

  let { icon, label, value, detail, history = [] }: Props = $props();
</script>

<section class="card" aria-label={label}>
  <span class="label"><Icon {icon} size={12} />{label}</span>
  <span class="value">{value}</span>
  <span class="detail">{detail}</span>
  <Sparkline values={history} />
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .value {
    font: var(--text-mono);
    font-size: 22px;
  }

  .detail {
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    font-weight: 400;
  }
</style>
