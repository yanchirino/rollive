<script lang="ts">
  import { Check, Volume2 } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import Popover from '$src/shared/ui/Popover.svelte';
  import type { DeviceKind } from './DeviceKind';
  import { deviceLabel } from './deviceLabel';
  import { deviceName } from './deviceName';
  import { chosenId, deviceList } from './deviceList';
  import { choose, devices } from './devices.svelte';
  import { playTestTone } from './playTestTone';

  interface Props {
    label: string;
    kinds: DeviceKind[];
    testAudio?: boolean;
  }

  let { label, kinds, testAudio = false }: Props = $props();
</script>

<Popover {label}>
  {#each kinds as kind (kind)}
    <p class="section">{t(deviceLabel[kind])}</p>
    {#each deviceList(kind) as device, index (device.deviceId)}
      {@const chosen = chosenId(kind) === device.deviceId}
      <button
        class="item"
        role="menuitemradio"
        aria-checked={chosen}
        onclick={() => choose(kind, device.deviceId)}
      >
        <span class="mark">
          {#if chosen}<Icon icon={Check} />{/if}
        </span>
        {deviceName(device, kind, index)}
      </button>
    {/each}
  {/each}
  {#if testAudio}
    <hr />
    <button class="item" role="menuitem" onclick={() => playTestTone(devices.speakerId)}>
      <span class="mark"><Icon icon={Volume2} /></span>
      {t('devices.testAudio')}
    </button>
  {/if}
</Popover>

<style>
  .section {
    margin: var(--space-sm) var(--space-sm) var(--space-xs);
    color: var(--color-text-tertiary);
    font: var(--text-micro);
    text-transform: uppercase;
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    height: 36px;
    padding: 0 var(--space-sm);
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--color-text-primary);
    text-align: left;
    white-space: nowrap;
  }

  .item:hover {
    background: var(--color-bg-hover);
  }

  .mark {
    display: grid;
    width: 20px;
  }

  hr {
    margin: var(--space-xs) 0;
    border: none;
    border-top: 1px solid var(--color-border-subtle);
  }
</style>
