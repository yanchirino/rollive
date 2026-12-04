<script lang="ts">
  import { frameRate } from '../settings/video/frameRate';
  import {
    Activity,
    CircleDot,
    Cpu,
    Gauge,
    HardDrive,
    MemoryStick,
    TriangleAlert,
  } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import Window from '$src/shared/ui/Window.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { formatBytes } from '$src/shared/format/formatBytes';
  import { formatGb } from '$src/shared/format/formatGb';
  import { formatNumber } from '$src/shared/format/formatNumber';
  import { now } from '$src/shared/time/clock';
  import { elapsed } from '$src/shared/time/elapsed';
  import type { Setup } from '$src/shared/bindings/Setup';
  import { recording } from '../recording/recordingStore.svelte';
  import SlowDiskBadge from '../recording/SlowDiskBadge.svelte';
  import { prefs } from '../settings/prefs/prefsStore.svelte';
  import { droppedPercent } from '../streaming/bitrate';
  import LinkDot from '../streaming/LinkDot.svelte';
  import PlatformLogo from '../streaming/PlatformLogo.svelte';
  import { platformNames } from '../streaming/platforms';
  import { bitrates, linkOf, streaming } from '../streaming/streamingStore.svelte';
  import CongestionMeter from './CongestionMeter.svelte';
  import FallbackWarning from './FallbackWarning.svelte';
  import MetricCard from './MetricCard.svelte';
  import { diskHours } from './diskHours';
  import { framePercent } from './framePercent';
  import { stats, statsHistory, watchStats } from './statsStore.svelte';

  interface Props {
    setup: Setup;
    onclose: () => void;
  }

  let { setup, onclose }: Props = $props();
  const percent = (value: number) => t('stats.percent', { value: formatNumber(value, 2) });
  const hoursLeft = $derived(diskHours(stats.diskSecondsLeft));
  const ms = (value: number, digits = 0) => t('stats.ms', { value: formatNumber(value, digits) });

  onMount(watchStats);
</script>

{#snippet footer()}
  <Button onclick={onclose}>{t('common.close')}</Button>
{/snippet}

<Window title={t('stats.title')} {onclose} {footer}>
  <div class="content">
    <div class="cards">
      <MetricCard
        icon={Gauge}
        label={t('stats.fps')}
        value={formatNumber(stats.fps, 1)}
        detail={t('stats.fpsTarget', { fps: frameRate(setup.video.frameRate) })}
        history={statsHistory.fps}
      />
      <MetricCard
        icon={Cpu}
        label={t('stats.cpu')}
        value={t('stats.percent', { value: formatNumber(stats.cpuPercent, 1) })}
        detail={t('stats.cpuSystem', { value: formatNumber(stats.systemCpuPercent, 1) })}
        history={statsHistory.cpuPercent}
      />
      <MetricCard
        icon={MemoryStick}
        label={t('stats.ram')}
        value={t('stats.mb', { value: formatNumber(stats.ramMb) })}
        detail={t('stats.ramSystem', {
          used: formatGb(stats.ramUsedMb, 1),
          total: formatGb(stats.ramTotalMb),
        })}
        history={statsHistory.ramMb}
      />
      <MetricCard
        icon={TriangleAlert}
        label={t('stats.skipped')}
        value={percent(framePercent(stats.skippedFrames, stats.encodedFrames))}
        detail={t('stats.skippedDetail', {
          frames: formatNumber(stats.skippedFrames),
          total: formatNumber(stats.encodedFrames),
        })}
        history={statsHistory.skippedFrames}
      />
      <MetricCard
        icon={Activity}
        label={t('stats.lagged')}
        value={percent(framePercent(stats.laggedFrames, stats.renderedFrames))}
        detail={t('stats.laggedDetail', {
          frames: formatNumber(stats.laggedFrames),
          total: formatNumber(stats.renderedFrames),
        })}
        history={statsHistory.laggedFrames}
      />
      <MetricCard
        icon={HardDrive}
        label={t('stats.disk')}
        value={formatBytes(stats.diskFreeBytes)}
        detail={hoursLeft === null ? t('stats.noEstimate') : t('stats.hours', { hours: hoursLeft })}
        history={statsHistory.diskFreeBytes}
      />
    </div>

    <div class="timings">
      <span class="timing">
        {t('stats.renderTime')}<span class="mono">{ms(stats.renderMs, 1)}</span>
      </span>
      <span class="timing">
        {t('stats.readback')}<span class="mono">{ms(stats.readbackMs, 1)}</span>
      </span>
    </div>

    <h3 class="section">{t('stats.outputs')}</h3>
    <table class="table">
      <thead>
        <tr>
          <th>{t('stats.output')}</th>
          <th>{t('stats.state')}</th>
          <th>{t('stats.bitrate')}</th>
          <th>{t('stats.dropped')}</th>
          <th>{t('stats.congestion')}</th>
          <th>{t('stats.duration')}</th>
          <th>{t('stats.data')}</th>
          <th>{t('stats.queue')}</th>
        </tr>
      </thead>
      <tbody>
        {#if recording.active}
          <tr>
            <td class="name">
              <Icon icon={CircleDot} size={14} />{t('stats.recording')}
              {#if recording.fallback}<FallbackWarning />{/if}
            </td>
            <td>
              <span class="state">
                <span class="recording">{t('stats.recordingState')}</span>
                {#if stats.slowDisk}<SlowDiskBadge />{/if}
              </span>
            </td>
            <td class="mono">{t('stats.kbps', { value: formatNumber(stats.recordingKbps) })}</td>
            <td class="none">{t('stats.none')}</td>
            <td class="none">{t('stats.none')}</td>
            <td class="mono">{elapsed(recording.startedAt ?? now(), now())}</td>
            <td></td>
            <td class="mono" class:warn={stats.slowDisk}>{ms(stats.recordingQueueMs)}</td>
          </tr>
        {/if}
        {#each (prefs.value?.destinations ?? []).filter( (d) => linkOf(d.id) ) as destination (destination.id)}
          {@const link = linkOf(destination.id)}
          {#if link}
            <tr>
              <td class="name">
                <PlatformLogo platform={destination.platform} size={14} />
                {destination.name} · {platformNames[destination.platform]}
                {#if streaming.fallback}<FallbackWarning />{/if}
              </td>
              <td><LinkDot state={link.state} /></td>
              <td class="mono">
                {t('stats.kbps', { value: formatNumber(bitrates[destination.id] ?? 0) })}
              </td>
              <td class="mono" class:warn={link.droppedPackets > 0}>
                {formatNumber(link.droppedPackets)} ({percent(
                  droppedPercent(link.droppedPackets, link.sentPackets),
                )})
              </td>
              <td><CongestionMeter value={link.congestion} /></td>
              <td class="mono">{elapsed(streaming.startedAt ?? now(), now())}</td>
              <td class="mono">{formatBytes(link.bytesSent)}</td>
              <td class="mono">{ms(link.bufferedMs)}</td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </div>
</Window>

<style>
  .content {
    padding: var(--space-xl);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: var(--space-md);
  }

  .timings {
    display: grid;
    grid-template-columns: 1fr 1fr;
    margin-top: var(--space-md);
    border: 1px solid var(--color-border-subtle);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
  }

  .timing {
    display: flex;
    justify-content: space-between;
    padding: var(--space-md) var(--space-lg);
    font: var(--text-body);
  }

  .timing + .timing {
    border-left: 1px solid var(--color-border-subtle);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .section {
    margin: var(--space-xl) 0 var(--space-sm);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-transform: uppercase;
  }

  .table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    padding: var(--space-sm) var(--space-md);
    background: var(--color-bg-raised);
    color: var(--color-text-tertiary);
    font: var(--text-caption);
    text-align: left;
    text-transform: uppercase;
  }

  td {
    padding: var(--space-md);
    border-bottom: 1px solid var(--color-border-subtle);
    font: var(--text-body);
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .mono {
    font: var(--text-mono);
  }

  .recording {
    color: var(--color-live-default);
  }

  .warn {
    color: var(--color-warning-default);
  }

  .none {
    color: var(--color-text-tertiary);
  }
</style>
