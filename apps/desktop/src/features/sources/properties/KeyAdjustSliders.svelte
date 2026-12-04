<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import Slider from '$src/shared/ui/Slider.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import type { KeyAdjust } from '$src/shared/bindings/KeyAdjust';
  import type { MessageKey } from '$src/shared/i18n/types';

  interface Props {
    adjust: KeyAdjust;
    onchange: (adjust: KeyAdjust) => void;
  }

  let { adjust, onchange }: Props = $props();
  const STEP = 0.01;
  const fields: readonly { key: keyof KeyAdjust; label: MessageKey; min: number; max: number }[] = [
    { key: 'opacity', label: 'filters.opacity', min: 0, max: 1 },
    { key: 'contrast', label: 'filters.contrast', min: -4, max: 4 },
    { key: 'brightness', label: 'filters.brightness', min: -1, max: 1 },
    { key: 'gamma', label: 'filters.gamma', min: -1, max: 1 },
  ];
  const display = (key: keyof KeyAdjust, value: number) =>
    key === 'opacity'
      ? t('filters.percent', { value: Math.round(value * PERCENT) })
      : formatNumber(value, 2);
</script>

<h4>{t('filters.afterKey')}</h4>
{#each fields as field (field.key)}
  <Slider
    label={t(field.label)}
    value={adjust[field.key]}
    min={field.min}
    max={field.max}
    step={STEP}
    display={(v) => display(field.key, v)}
    onchange={(v) => onchange({ ...adjust, [field.key]: v })}
  />
{/each}

<style>
  h4 {
    margin: 0;
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }
</style>
