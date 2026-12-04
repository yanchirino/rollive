<script lang="ts">
  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    step: number;
    display: (value: number) => string;
    onchange: (value: number) => void;
  }

  let { label, value, min, max, step, display, onchange }: Props = $props();
  // Follows the thumb while dragging; the setup only changes on release.
  let shown = $derived(value);
</script>

<label class="slider">
  <span class="head"><span>{label}</span><span class="value">{display(shown)}</span></span>
  <input
    type="range"
    {min}
    {max}
    {step}
    value={shown}
    aria-label={label}
    oninput={(e) => (shown = Number(e.currentTarget.value))}
    onchange={(e) => onchange(Number(e.currentTarget.value))}
  />
</label>

<style>
  .slider {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .head {
    display: flex;
    justify-content: space-between;
  }

  .value {
    color: var(--color-text-primary);
    font: var(--text-mono-small);
  }

  input {
    width: 100%;
    accent-color: var(--color-accent-default);
  }
</style>
