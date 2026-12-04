<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import Slider from '$src/shared/ui/Slider.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import type { FilterKind } from '$src/shared/bindings/FilterKind';
  import { slidersOf, unitKeys } from './filterFields';

  interface Props {
    kind: FilterKind;
    onedit: (change: Partial<FilterKind>) => void;
  }

  let { kind, onedit }: Props = $props();
  const MAX_DIGITS = 2;
  const fields = $derived(slidersOf(kind));
  const values = $derived(new Map(Object.entries(kind)));

  function display(unit: keyof typeof unitKeys, value: number) {
    const digits = Number.isInteger(value) ? 0 : MAX_DIGITS;
    const shown = unit === 'percent' ? Math.round(value * PERCENT) : formatNumber(value, digits);
    return t(unitKeys[unit], { value: shown });
  }
</script>

{#each fields as field (field.label)}
  <Slider
    label={t(field.label)}
    value={Number(values.get(field.key))}
    min={field.min}
    max={field.max}
    step={field.step}
    display={(v) => display(field.unit, v)}
    onchange={(v) => onedit({ [field.key]: v } as Partial<FilterKind>)}
  />
{/each}
