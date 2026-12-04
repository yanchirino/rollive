<script lang="ts">
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { PushKey } from '$src/shared/bindings/PushKey';

  interface Props {
    push: PushKey;
    label: string;
    delayLabel: string;
    onchange: (push: PushKey) => void;
  }

  let { push, label, delayLabel, onchange }: Props = $props();
  const MAX_DELAY_MS = 10_000;
</script>

<span class="push">
  <input
    type="checkbox"
    checked={push.enabled}
    aria-label={label}
    onchange={(e) => onchange({ ...push, enabled: e.currentTarget.checked })}
  />
  <NumberField
    value={push.delayMs}
    label={delayLabel}
    min={0}
    max={MAX_DELAY_MS}
    suffix={t('units.ms')}
    disabled={!push.enabled}
    compact
    onchange={(delayMs) => onchange({ ...push, delayMs })}
  />
</span>

<style>
  .push {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }
</style>
