<script lang="ts">
  import type { Align } from '$src/shared/bindings/Align';
  import type { Alignment } from '$src/shared/bindings/Alignment';
  import type { MessageKey } from '$src/shared/i18n/types';
  import { t } from '$src/shared/i18n/translator.svelte';

  interface Props {
    label: string;
    value: Alignment;
    disabled?: boolean;
    onchange: (value: Alignment) => void;
  }

  let { label, value, disabled = false, onchange }: Props = $props();
  const ALIGNS: readonly Align[] = ['start', 'center', 'end'];
  const rowLabels: Record<Align, MessageKey> = {
    start: 'transform.top',
    center: 'transform.middle',
    end: 'transform.bottom',
  };
  const columnLabels: Record<Align, MessageKey> = {
    start: 'transform.left',
    center: 'transform.center',
    end: 'transform.right',
  };
</script>

<div class="grid" role="group" aria-label={label}>
  {#each ALIGNS as row (row)}
    {#each ALIGNS as column (column)}
      {@const on = value.x === column && value.y === row}
      <button
        class:on
        {disabled}
        aria-label={t('transform.alignTo', { v: t(rowLabels[row]), h: t(columnLabels[column]) })}
        aria-pressed={on}
        onclick={() => onchange({ x: column, y: row })}
      ></button>
    {/each}
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(3, 12px);
    gap: 2px;
  }

  button {
    width: 12px;
    height: 12px;
    padding: 0;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-sm);
    background: var(--color-bg-canvas);
    cursor: pointer;
  }

  button.on {
    border-color: var(--color-accent-default);
    background: var(--color-accent-default);
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
