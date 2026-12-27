<script lang="ts">
  import { PERCENT } from '$src/shared/units/units';
  import { frameRate } from '../settings/video/frameRate';
  import { Activity, ChevronDown } from '@lucide/svelte';
  import BrandLogo from '$src/shared/brand/BrandLogo.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { setups } from '../setups/setupStore.svelte';
  import RecordButton from '../recording/RecordButton.svelte';
  import TransmitButton from '../streaming/TransmitButton.svelte';
  import ReplayButton from '../replay/ReplayButton.svelte';
  import VirtualCameraButton from '../virtualCamera/VirtualCameraButton.svelte';
  import ScreenDeniedButton from '../sources/capture/ScreenDeniedButton.svelte';
  import UpdateButton from '../updates/UpdateButton.svelte';
  import { onMount } from 'svelte';
  import { stats, watchStats } from '../stats/statsStore.svelte';
  import UsageMeter from '../stats/UsageMeter.svelte';
  import { formatGb } from '$src/shared/format/formatGb';
  import { resolution } from '../setups/resolution';
  import { isStreaming } from '../setups/setupKinds';
  import { View } from './View';
  import { openView } from './studioStore.svelte';

  const active = $derived(setups.active);
  const title = $derived(active && isStreaming(active.kind) ? active.broadcast.title.trim() : '');
  const ramTotal = $derived(Math.max(stats.ramTotalMb, 1));
  const gb = (mb: number) => formatGb(mb, 1);

  onMount(watchStats);
</script>

<header class="header" data-tauri-drag-region>
  <span class="brand"><BrandLogo /></span>
  <div class="doc" data-tauri-drag-region>
    {#if title}<strong>{title}</strong>{/if}
    <button class="setup" onclick={() => openView(View.Setups)}>
      {t('header.setup')}
      {active?.name ?? t('header.noSetup')}
      <Icon icon={ChevronDown} size={12} />
      {#if active}
        {t('header.format', {
          resolution: resolution(active.video.outputWidth, active.video.outputHeight),
          fps: frameRate(active.video.frameRate),
        })}
      {/if}
    </button>
  </div>
  <button class="metrics" aria-label={t('header.stats')} onclick={() => openView(View.Stats)}>
    {#if active}
      <span class="chip">
        <Icon icon={Activity} size={12} />{t('header.fps', {
          fps: frameRate(active.video.frameRate),
        })}
      </span>
    {/if}
    <UsageMeter
      app={stats.cpuPercent / PERCENT}
      system={stats.systemCpuPercent / PERCENT}
      appLabel={t('header.percent', { value: Math.round(stats.cpuPercent) })}
      systemLabel={t('header.percent', { value: Math.round(stats.systemCpuPercent) })}
      title={t('usage.cpu')}
    />
    <UsageMeter
      app={stats.ramMb / ramTotal}
      system={stats.ramUsedMb / ramTotal}
      appLabel={t('header.gb', { value: gb(stats.ramMb) })}
      systemLabel={t('header.gb', { value: gb(stats.ramUsedMb) })}
      title={t('usage.memory')}
      totalLabel={t('header.gb', { value: gb(stats.ramTotalMb) })}
    />
  </button>
  {#if active?.recording.replay.enabled}<ReplayButton
      seconds={active.recording.replay.seconds}
    />{/if}
  <ScreenDeniedButton />
  <UpdateButton />
  <RecordButton disabled={!active} />
  {#if active && isStreaming(active.kind)}<TransmitButton />{/if}
  {#if active?.kind === 'call'}<VirtualCameraButton collection={active.scenes} />{/if}
</header>

<style>
  .header {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    height: 52px;
    padding: 0 var(--space-lg) 0 96px;
    border-bottom: 1px solid var(--color-border-subtle);
    background: var(--color-bg-surface);
  }

  .brand {
    display: flex;
  }

  .doc {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-width: 0;
  }

  strong {
    overflow: hidden;
    max-width: 100%;
    font: var(--text-body-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
  }

  .setup {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    padding: 2px var(--space-sm);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-text-secondary);
    font: var(--text-small);
    white-space: nowrap;
    cursor: pointer;
  }

  .setup:hover {
    background: var(--color-bg-hover);
  }

  .metrics {
    display: flex;
    gap: 6px;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 var(--space-sm);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-sm);
    background: var(--color-bg-raised);
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
  }
</style>
