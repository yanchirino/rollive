<script lang="ts">
  import { clamp } from '$src/shared/math/clamp';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';

  interface Props {
    app: number;
    system: number;
    appLabel: string;
    systemLabel: string;
    title: string;
    totalLabel?: string;
  }

  let { app, system, appLabel, systemLabel, title, totalLabel }: Props = $props();
  const SIZE = 20;
  const STROKE = 2.5;
  const OUTER = (SIZE - STROKE) / 2;
  const INNER = OUTER - STROKE - 1;
  const dash = (radius: number, share: number) => {
    const length = 2 * Math.PI * radius;
    return `${clamp(share, 0, 1) * length} ${length}`;
  };
</script>

{#snippet card()}
  <span class="card">
    <strong>{title}</strong>
    <span class="row"><i class="dot app-dot"></i>{t('usage.app')}<b>{appLabel}</b></span>
    <span class="row"><i class="dot system-dot"></i>{t('usage.system')}<b>{systemLabel}</b></span>
    {#if totalLabel}
      <span class="row total"><i class="dot"></i>{t('usage.total')}<b>{totalLabel}</b></span>
    {/if}
  </span>
{/snippet}

<Tooltip content={card} placement={TooltipPlacement.Below}>
  <span class="meter">
    <svg width={SIZE} height={SIZE} viewBox="0 0 {SIZE} {SIZE}" aria-hidden="true">
      <g transform="rotate(-90 {SIZE / 2} {SIZE / 2})" fill="none" stroke-width={STROKE}>
        <circle class="track" cx={SIZE / 2} cy={SIZE / 2} r={OUTER} />
        <circle class="track" cx={SIZE / 2} cy={SIZE / 2} r={INNER} />
        <circle
          class="system"
          cx={SIZE / 2}
          cy={SIZE / 2}
          r={OUTER}
          stroke-dasharray={dash(OUTER, system)}
        />
        <circle
          class="app"
          cx={SIZE / 2}
          cy={SIZE / 2}
          r={INNER}
          stroke-dasharray={dash(INNER, app)}
        />
      </g>
    </svg>
    <span class="app-value">{appLabel}</span>
    <span class="system-value">{systemLabel}</span>
  </span>
</Tooltip>

<style>
  .meter {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 var(--space-sm) 0 var(--space-xs);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-sm);
    background: var(--color-bg-raised);
    font: var(--text-mono-small);
  }

  circle {
    stroke-linecap: round;
  }

  .track {
    stroke: var(--color-bg-hover);
  }

  .system {
    stroke: var(--color-text-tertiary);
  }

  .app {
    stroke: var(--color-accent-default);
  }

  .card {
    display: grid;
    gap: 6px;
    min-width: 160px;
    font: var(--text-label);
  }

  .card strong {
    color: var(--color-text-primary);
    font-weight: 600;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-secondary);
    font-weight: 400;
  }

  .row b {
    margin-left: auto;
    color: var(--color-text-primary);
    font: var(--text-mono-small);
  }

  .total {
    padding-top: 6px;
    border-top: 1px solid var(--color-border-subtle);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .app-dot {
    background: var(--color-accent-default);
  }

  .system-dot {
    background: var(--color-text-tertiary);
  }

  .app-value {
    color: var(--color-text-primary);
  }

  .system-value {
    color: var(--color-text-tertiary);
  }
</style>
