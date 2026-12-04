<script lang="ts">
  import { hexOf, packedOf } from '../color/packedColor';

  interface Props {
    value: number;
    label: string;
    onchange?: (value: number) => void;
  }

  let { value = $bindable(), label, onchange }: Props = $props();
</script>

<label class="color">
  <input
    type="color"
    aria-label={label}
    value={hexOf(value)}
    oninput={(e) => (value = packedOf(e.currentTarget.value))}
    onchange={(e) => {
      value = packedOf(e.currentTarget.value);
      onchange?.(value);
    }}
  />
  <span>{hexOf(value).toUpperCase()}</span>
</label>

<style>
  .color {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 32px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-mono);
  }

  input {
    width: 18px;
    height: 18px;
    padding: 0;
    border: none;
    background: none;
  }
</style>
