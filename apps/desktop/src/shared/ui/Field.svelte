<script lang="ts">
  import { focusOnMount } from './focusOnMount';

  interface Props {
    value: string;
    label: string;
    placeholder?: string;
    mono?: boolean;
    type?: 'text' | 'password' | 'number' | 'search' | 'date';
    focus?: boolean;
    invalid?: boolean;
    disabled?: boolean;
    onchange?: () => void;
    /** Takes Escape for itself, so it does not also close the window around the field. */
    oncancel?: () => void;
    suffix?: string;
    min?: string;
    max?: string;
    maxlength?: number;
  }

  let {
    value = $bindable(),
    label,
    placeholder,
    mono = false,
    type = 'text',
    focus = false,
    invalid = false,
    disabled = false,
    onchange,
    oncancel,
    suffix,
    min,
    max,
    maxlength,
  }: Props = $props();

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape' || !oncancel) return;
    event.stopPropagation();
    oncancel();
  }
</script>

{#snippet input()}
  <input
    class="field"
    class:mono
    class:suffixed={suffix}
    style:--suffix-chars={suffix?.length}
    class:invalid
    aria-label={label}
    aria-invalid={invalid}
    {placeholder}
    {type}
    {min}
    {max}
    {maxlength}
    {disabled}
    bind:value
    {onchange}
    {onkeydown}
    use:focusOnMount={focus}
  />
{/snippet}

{#if suffix}
  <span class="affix">
    {@render input()}
    <span class="suffix">{suffix}</span>
  </span>
{:else}
  {@render input()}
{/if}

<style>
  .field {
    height: 32px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-body);
    /* stylelint-disable-next-line property-no-vendor-prefix -- WebKit only knows the prefixed one */
    -webkit-user-select: text;
    user-select: text;
  }

  .field::placeholder {
    color: var(--color-text-tertiary);
  }

  .field:disabled {
    color: var(--color-text-tertiary);
  }

  .invalid {
    border-color: var(--color-live-default);
  }

  .mono {
    font: var(--text-mono);
  }

  .field[type='date'] {
    color-scheme: dark;
  }

  .field[type='number'] {
    appearance: textfield;
  }

  .field::-webkit-inner-spin-button,
  .field::-webkit-outer-spin-button {
    margin: 0;
    appearance: none;
  }

  .affix {
    position: relative;
    display: inline-flex;
  }

  .suffixed {
    width: 100%;
    padding-right: calc(var(--suffix-chars) * 1ch + 2 * var(--space-md));
    text-align: right;
  }

  .suffix {
    position: absolute;
    top: 50%;
    right: var(--space-md);
    color: var(--color-text-tertiary);
    font: var(--text-mono-small);
    transform: translateY(-50%);
    pointer-events: none;
  }
</style>
