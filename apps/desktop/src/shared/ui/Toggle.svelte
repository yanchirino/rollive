<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  }

  let { checked = $bindable(), label, disabled = false, onchange }: Props = $props();

  function toggle() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<button
  class="toggle"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={toggle}
>
  <span class="knob"></span>
</button>

<style>
  .toggle {
    position: relative;
    width: 34px;
    height: 20px;
    padding: 0;
    border: none;
    border-radius: var(--radius-full);
    background: var(--color-border-default);
    cursor: pointer;
  }

  .toggle:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .toggle[aria-checked='true'] {
    background: var(--color-accent-default);
  }

  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--color-text-on-danger);
    transition: transform 0.15s;
  }

  .toggle[aria-checked='true'] .knob {
    transform: translateX(14px);
  }
</style>
