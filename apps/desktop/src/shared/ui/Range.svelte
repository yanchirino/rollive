<script lang="ts">
  import { PERCENT } from '../units/units';

  interface Props {
    value: number;
    min: number;
    max: number;
    step?: number;
    label: string;
    valueText?: string;
    disabled?: boolean;
    /** Colours the track up to the knob; off for values that start in the middle. */
    filled?: boolean;
    oninput?: (value: number) => void;
    onchange: (value: number) => void;
  }

  let {
    value,
    min,
    max,
    step,
    label,
    valueText,
    disabled = false,
    filled = true,
    oninput,
    onchange,
  }: Props = $props();
  const fill = $derived(filled && max > min ? ((value - min) / (max - min)) * PERCENT : 0);
</script>

<input
  type="range"
  {min}
  {max}
  {step}
  {value}
  {disabled}
  aria-label={label}
  aria-valuetext={valueText}
  style:--fill="{fill}%"
  oninput={(e) => oninput?.(Number(e.currentTarget.value))}
  onchange={(e) => onchange(Number(e.currentTarget.value))}
/>

<style>
  input {
    display: block;
    flex: 1;
    width: 100%;
    min-width: 0;
    height: 14px;
    margin: 0;
    appearance: none;
    background: none;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(
      to right,
      var(--color-accent-default) var(--fill),
      var(--color-border-default) var(--fill)
    );
  }

  input::-webkit-slider-thumb {
    width: 18px;
    height: 12px;
    margin-top: -4px;
    border: none;
    border-radius: 3px;
    appearance: none;
    background: var(--color-text-primary);
  }

  input:disabled {
    cursor: default;
    opacity: 0.4;
  }

  input:focus-visible {
    outline: none;
  }

  input:focus-visible::-webkit-slider-thumb {
    box-shadow: 0 0 0 3px var(--color-accent-subtle);
  }
</style>
