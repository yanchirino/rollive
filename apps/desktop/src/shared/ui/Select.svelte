<script lang="ts" generics="T extends string | number">
  interface Props {
    value: T;
    label: string;
    options: readonly { value: T; label: string }[];
    disabled?: boolean;
    onchange?: (value: T) => void;
  }

  let { value = $bindable(), label, options, disabled = false, onchange }: Props = $props();
</script>

<select class="select" aria-label={label} {disabled} bind:value onchange={() => onchange?.(value)}>
  {#each options as option (option.value)}
    <option value={option.value}>{option.label}</option>
  {/each}
</select>

<style>
  .select {
    height: 32px;
    padding: 0 var(--space-md);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-canvas);
    color: var(--color-text-primary);
    font: var(--text-body);
  }
</style>
