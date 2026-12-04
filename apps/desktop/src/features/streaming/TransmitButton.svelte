<script lang="ts">
  import { Radio } from '@lucide/svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Tooltip from '$src/shared/ui/Tooltip.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { now } from '$src/shared/time/clock';
  import { elapsed } from '$src/shared/time/elapsed';
  import { prefs } from '../settings/prefs/prefsStore.svelte';
  import { setups } from '../setups/setupStore.svelte';
  import { View } from '../studio/View';
  import { openView } from '../studio/studioStore.svelte';
  import { startStreaming, stopStreaming, streaming } from './streamingStore.svelte';
  import { streamed } from './streamed';

  const hasTargets = $derived(
    setups.active ? streamed(setups.active, prefs.value?.destinations ?? []).length > 0 : false,
  );

  function transmit() {
    if (hasTargets) return startStreaming();
    openView(View.Settings);
  }
</script>

{#if streaming.active}
  <Tooltip text={t('stream.stop')}>
    <button class="live" aria-label={t('stream.stop')} onclick={stopStreaming}>
      <Icon icon={Radio} size={14} />{t('stream.badge', {
        time: elapsed(streaming.startedAt ?? now(), now()),
      })}
    </button>
  </Tooltip>
{:else}
  <Button variant="primary" disabled={!setups.active} onclick={transmit}>
    <Icon icon={Radio} />{t('header.transmit')}
  </Button>
{/if}

<style>
  .live {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
    height: 32px;
    padding: 0 var(--space-lg);
    border: 1px solid color-mix(in srgb, var(--color-success-default) 60%, transparent);
    border-radius: var(--radius-md);
    background: var(--color-success-subtle);
    color: var(--color-success-default);
    font: var(--text-mono);
    font-weight: 600;
    cursor: pointer;
  }
</style>
