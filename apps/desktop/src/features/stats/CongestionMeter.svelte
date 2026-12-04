<script lang="ts">
  import { clamp } from '$src/shared/math/clamp';
  import { PERCENT } from '$src/shared/units/units';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatNumber } from '$src/shared/format/formatNumber';

  interface Props {
    value: number;
  }

  let { value }: Props = $props();
  const WARNING_SHARE = 0.5;
  const share = $derived(clamp(value, 0, 1));
</script>

<span class="meter" class:warn={share >= WARNING_SHARE}>
  <span class="track"><span class="fill" style:width="{share * PERCENT}%"></span></span>
  {t('stats.percent', { value: formatNumber(share * PERCENT) })}
</span>

<style>
  .meter {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    color: var(--color-text-primary);
    font: var(--text-mono);
  }

  .track {
    width: 40px;
    height: 4px;
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--color-bg-hover);
  }

  .fill {
    display: block;
    height: 100%;
    background: var(--color-success-default);
  }

  .warn {
    color: var(--color-warning-default);
  }

  .warn .fill {
    background: var(--color-warning-default);
  }
</style>
