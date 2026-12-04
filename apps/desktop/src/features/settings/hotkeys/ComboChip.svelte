<script lang="ts">
  import { TriangleAlert, X } from '@lucide/svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { TooltipPlacement } from '$src/shared/ui/TooltipPlacement';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { KeyCombo } from '$src/shared/bindings/KeyCombo';
  import { keyCaps } from '../../hotkeys/accelerator';

  interface Props {
    combo: KeyCombo;
    action: string;
    recording: boolean;
    /** Another action this combination also runs. */
    clash: string | null;
    onrecord: () => void;
    onremove: () => void;
  }

  let { combo, action, recording, clash, onrecord, onremove }: Props = $props();
  const caps = $derived(keyCaps(combo).join(' '));
</script>

<span class="chip" class:warn={clash} class:recording>
  <button
    class="caps"
    aria-label={t('hotkeys.edit', { action })}
    aria-pressed={recording}
    onclick={onrecord}
  >
    {recording ? t('hotkeys.press') : caps}
  </button>
  <button class="remove" aria-label={t('hotkeys.remove', { keys: caps })} onclick={onremove}>
    <Icon icon={X} size={10} />
  </button>
</span>
{#if clash}
  <Tooltip text={t('hotkeys.clash', { action: clash })} placement={TooltipPlacement.Below}>
    <span class="clash" role="img" aria-label={t('hotkeys.clash', { action: clash })}>
      <Icon icon={TriangleAlert} size={14} />
    </span>
  </Tooltip>
{/if}

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    height: 22px;
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-sm);
    background: var(--color-bg-overlay);
  }

  .chip.warn {
    border-color: var(--color-warning-default);
    background: var(--color-warning-subtle);
  }

  .chip.recording {
    border-color: var(--color-accent-default);
    background: var(--color-accent-subtle);
  }

  button {
    display: inline-flex;
    align-items: center;
    height: 100%;
    padding: 0 var(--space-xs);
    border: none;
    background: none;
    cursor: pointer;
  }

  .caps {
    padding-left: var(--space-sm);
    color: var(--color-text-primary);
    font: var(--text-mono-small);
    white-space: pre;
  }

  .recording .caps {
    color: var(--color-accent-default);
  }

  .remove {
    padding-right: var(--space-sm);
    color: var(--color-text-tertiary);
  }

  .remove:hover {
    color: var(--color-text-primary);
  }

  .clash {
    display: inline-flex;
    color: var(--color-warning-default);
  }
</style>
