<script lang="ts">
  import { Headphones } from '@lucide/svelte';
  import { onDestroy } from 'svelte';
  import Icon from '$src/shared/ui/Icon.svelte';
  import type { MenuItem } from '$src/shared/ui/MenuItem';
  import { openContextMenu } from '$src/shared/ui/contextMenuStore.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { ThrottledValue } from '$src/shared/time/ThrottledValue.svelte';
  import type { Source } from '$src/shared/bindings/Source';
  import type { SourceAudio } from '$src/shared/bindings/SourceAudio';
  import { sourceIcon } from '../sources/sourceIcon';
  import { setSourceAudio } from '../setups/setupStore.svelte';
  import Fader from './Fader.svelte';
  import Meter from './Meter.svelte';
  import MixerButton from './MixerButton.svelte';
  import MuteButton from './MuteButton.svelte';
  import { levels } from './levels.svelte';
  import { METER_MIN_DB } from './meterScale';
  import { METER_TEXT_INTERVAL_MS } from './METER_TEXT_INTERVAL_MS';

  interface Props {
    source: Source;
    audio: SourceAudio;
    menu: MenuItem[];
  }

  let { source, audio, menu }: Props = $props();
  const meter = $derived(levels[source.id]);
  const peak = $derived(Math.max(...(meter ?? []).map((c) => c.peak), Number.NEGATIVE_INFINITY));
  const shownPeak = new ThrottledValue(Number.NEGATIVE_INFINITY, METER_TEXT_INTERVAL_MS);
  const level = $derived(
    shownPeak.current > METER_MIN_DB ? shownPeak.current.toFixed(1) : t('mixer.noSignal'),
  );

  $effect(() => shownPeak.push(peak));
  onDestroy(shownPeak.cancel);

  function update(change: Partial<SourceAudio>) {
    return setSourceAudio(source.id, { ...audio, ...change });
  }
</script>

<div
  class="channel"
  role="group"
  aria-label={source.name}
  oncontextmenu={(e) => openContextMenu(e, menu)}
>
  <span class="icon"><Icon icon={sourceIcon(source.kind)} size={14} /></span>
  <div class="track">
    <div class="head">
      <span class="name">{source.name}</span>
      {#if audio.muted}
        <span class="db muted">{t('mixer.silence')}</span>
      {:else}
        <span class="db">{t('mixer.db', { value: level })}</span>
      {/if}
    </div>
    <Meter channels={meter} />
    <Fader
      volumeDb={audio.volumeDb}
      name={source.name}
      onchange={(volumeDb) => update({ volumeDb })}
    />
  </div>
  <div class="buttons">
    <MuteButton muted={audio.muted} onchange={(muted) => update({ muted })} />
    <MixerButton
      icon={Headphones}
      label={t('mixer.monitor')}
      pressed={audio.monitoring !== 'off'}
      onclick={() =>
        update({ monitoring: audio.monitoring === 'off' ? 'monitorAndOutput' : 'off' })}
    />
  </div>
</div>

<style>
  .channel {
    display: grid;
    grid-template-columns: 14px minmax(0, 1fr) auto;
    column-gap: var(--space-sm);
    height: 56px;
  }

  .icon {
    display: flex;
    align-items: center;
    height: 18px;
    color: var(--color-text-secondary);
  }

  .track {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 18px;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--color-text-primary);
    font: var(--text-body-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .db {
    color: var(--color-text-secondary);
    font: var(--text-mono-small);
    white-space: nowrap;
  }

  .db.muted {
    color: var(--color-live-default);
  }

  .buttons {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    height: 48px;
    margin-left: var(--space-xs);
  }
</style>
