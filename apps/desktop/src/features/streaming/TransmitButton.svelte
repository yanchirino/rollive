<script lang="ts">
  import { LoaderCircle, Radio } from '@lucide/svelte';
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
  import { startStreaming, stopStreaming, streaming, switching } from './streamingStore.svelte';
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
    <button
      class="live"
      aria-label={t('stream.stop')}
      disabled={switching.busy}
      onclick={stopStreaming}
    >
      {#if switching.busy}
        <span class="spin"><Icon icon={LoaderCircle} size={14} /></span>{t('stream.stopping')}
      {:else}
        <Icon icon={Radio} size={14} />{t('stream.badge', {
          time: elapsed(streaming.startedAt ?? now(), now()),
        })}
      {/if}
    </button>
  </Tooltip>
{:else}
  <Button variant="primary" disabled={!setups.active || switching.busy} onclick={transmit}>
    {#if switching.busy}
      <span class="spin"><Icon icon={LoaderCircle} /></span>{t('stream.starting')}
    {:else}
      <Icon icon={Radio} />{t('header.transmit')}
    {/if}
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

  .live:disabled {
    cursor: default;
    opacity: 0.7;
  }

  .spin {
    display: inline-flex;
    animation: spin 1s linear infinite;
  }
</style>
