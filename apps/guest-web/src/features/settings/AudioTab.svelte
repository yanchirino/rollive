<script lang="ts">
  import { t } from '$src/shared/i18n/translator';
  import { DeviceKind } from '../devices/DeviceKind';
  import DeviceSelect from '../devices/DeviceSelect.svelte';
  import LevelMeter from '../devices/LevelMeter.svelte';
  import { devices } from '../devices/devices.svelte';
  import { playTestTone } from '../devices/playTestTone';
  import { speakerSelectable } from '../devices/speakerSelectable';

  let mic = $derived(devices.local?.getAudioTracks()[0]);
</script>

<div class="tab">
  <p class="label">{t('devices.mic')}</p>
  <DeviceSelect kind={DeviceKind.Mic} />
  {#if mic}<LevelMeter track={mic} />{/if}
  {#if speakerSelectable()}
    <p class="label">{t('devices.speaker')}</p>
    <div class="row">
      <DeviceSelect kind={DeviceKind.Speaker} />
      <button class="secondary" onclick={() => playTestTone(devices.speakerId)}>
        {t('devices.test')}
      </button>
    </div>
  {/if}
</div>

<style>
  .tab {
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  .label {
    margin: var(--space-md) 0 0;
    color: var(--color-text-secondary);
    font: var(--text-label);
  }

  .label:first-child {
    margin-top: 0;
  }

  .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--space-md);
  }
</style>
