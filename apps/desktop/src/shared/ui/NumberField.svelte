<script lang="ts">
  import { clamp } from '../math/clamp';
  import Field from './Field.svelte';

  interface Props {
    value: number;
    label: string;
    min: number;
    max: number;
    suffix?: string;
    decimals?: number;
    compact?: boolean;
    disabled?: boolean;
    onchange?: (value: number) => void;
  }

  let {
    value = $bindable(),
    label,
    min,
    max,
    suffix,
    decimals = 0,
    compact = false,
    disabled = false,
    onchange,
  }: Props = $props();
  let text = $derived(String(value));

  function commit() {
    value = clamp(Number(Number(text).toFixed(decimals)), min, max);
    text = String(value);
    onchange?.(value);
  }
</script>

<span class="number" class:compact>
  <Field bind:value={text} {label} type="number" mono {suffix} {disabled} onchange={commit} />
</span>

<style>
  .number {
    display: flex;
    width: 140px;
  }

  .compact {
    width: 80px;
  }

  .number :global(input) {
    width: 100%;
    min-width: 0;
  }
</style>
