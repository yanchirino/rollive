<script lang="ts">
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import Icon from '$src/shared/ui/Icon.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Monitoring } from '$src/shared/bindings/Monitoring';
  import type { Source } from '$src/shared/bindings/Source';
  import type { SourceAudio } from '$src/shared/bindings/SourceAudio';
  import { sourceIcon } from '../../sources/sourceIcon';
  import { setSourceAudio } from '../../setups/setupStore.svelte';
  import Meter from '../Meter.svelte';
  import { FADER_MIN_DB, VOLUME_MAX_DB } from '../faderScale';
  import { levels } from '../levels.svelte';
  import TrackChecks from '../TrackChecks.svelte';
  import PushCell from './PushCell.svelte';
  import { balanceLabel } from './balanceLabel';
  import { monitoringOptions } from './monitoringOptions';

  interface Props {
    source: Source;
    audio: SourceAudio;
  }

  let { source, audio }: Props = $props();
  const BALANCE_STEP = 0.01;
  const VOLUME_DECIMALS = 1;
  const MIN_SYNC_MS = -950;
  const MAX_SYNC_MS = 20000;
  const options = $derived(labelledOptions(monitoringOptions));

  function update(change: Partial<SourceAudio>) {
    return setSourceAudio(source.id, { ...audio, ...change });
  }
</script>

<div class="row">
  <span class="name"><Icon icon={sourceIcon(source.kind)} size={14} />{source.name}</span>
  <Meter channels={audio.muted ? undefined : levels[source.id]} />
  <NumberField
    value={audio.volumeDb}
    label={t('mixer.volume', { name: source.name })}
    min={FADER_MIN_DB}
    max={VOLUME_MAX_DB}
    decimals={VOLUME_DECIMALS}
    suffix={t('units.db')}
    onchange={(volumeDb) => update({ volumeDb })}
  />
  <input
    type="checkbox"
    checked={audio.mono}
    aria-label={t('audio.mono')}
    onchange={(e) => update({ mono: e.currentTarget.checked })}
  />
  <span class="balance">
    <input
      type="range"
      min="-1"
      max="1"
      step={BALANCE_STEP}
      value={audio.balance}
      aria-label={t('audio.balance')}
      onchange={(e) => update({ balance: Number(e.currentTarget.value) })}
    />
    <span class="mono">
      {balanceLabel(
        audio.balance,
        t('audio.balance.left'),
        t('audio.balance.right'),
        t('audio.balance.center'),
      )}
    </span>
  </span>
  <NumberField
    value={audio.syncOffsetMs}
    label={t('audio.sync')}
    min={MIN_SYNC_MS}
    max={MAX_SYNC_MS}
    suffix={t('units.ms')}
    onchange={(syncOffsetMs) => update({ syncOffsetMs })}
  />
  <Select
    value={audio.monitoring}
    label={t('audio.monitoring')}
    {options}
    onchange={(monitoring: Monitoring) => update({ monitoring })}
  />
  {#if source.kind.type === 'audioInput'}
    <PushCell
      push={audio.pushToTalk}
      label={t('audio.pushToTalk')}
      delayLabel={t('audio.pushDelay', { action: t('audio.pushToTalk') })}
      onchange={(pushToTalk) => update({ pushToTalk })}
    />
    <PushCell
      push={audio.pushToMute}
      label={t('audio.pushToMute')}
      delayLabel={t('audio.pushDelay', { action: t('audio.pushToMute') })}
      onchange={(pushToMute) => update({ pushToMute })}
    />
  {:else}
    <span></span><span></span>
  {/if}
  <TrackChecks
    value={audio.tracks}
    label={(n) => t('audio.trackOf', { n, name: source.name })}
    onchange={(tracks) => update({ tracks })}
  />
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: var(--audio-columns);
    gap: var(--space-md);
    align-items: center;
    min-height: 48px;
    padding: 0 var(--space-md);
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .row:hover {
    background: var(--color-bg-surface);
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    overflow: hidden;
    font: var(--text-body-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row > :global(.number) {
    width: 100%;
  }

  input[type='checkbox'],
  input[type='range'] {
    accent-color: var(--color-accent-default);
  }

  .balance {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .balance input {
    flex: 1;
    min-width: 0;
  }

  .mono {
    width: 36px;
    color: var(--color-text-secondary);
    font: var(--text-mono);
    text-align: right;
  }
</style>
