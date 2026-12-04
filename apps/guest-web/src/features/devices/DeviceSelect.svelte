<script lang="ts">
  import { ChevronDown } from '@lucide/svelte';
  import { t } from '$src/shared/i18n/translator';
  import Icon from '$ui/Icon.svelte';
  import type { DeviceKind } from './DeviceKind';
  import { deviceIcon } from './deviceIcon';
  import { deviceLabel } from './deviceLabel';
  import { deviceName } from './deviceName';
  import { chosenId, deviceList } from './deviceList';
  import { choose } from './devices.svelte';

  interface Props {
    kind: DeviceKind;
    pill?: boolean;
  }

  let { kind, pill = false }: Props = $props();
</script>

<label class="select" class:pill>
  {#if pill}<Icon icon={deviceIcon[kind]} />{/if}
  <span class="sr-only">{t(deviceLabel[kind])}</span>
  <select value={chosenId(kind)} onchange={(e) => choose(kind, e.currentTarget.value)}>
    {#each deviceList(kind) as device, index (device.deviceId)}
      <option value={device.deviceId}>{deviceName(device, kind, index)}</option>
    {/each}
  </select>
  <Icon icon={ChevronDown} />
</label>

<style>
  .select {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    height: 40px;
    padding: 0 var(--space-md) 0 var(--space-lg);
    border: 1px solid var(--color-border-default);
    border-radius: var(--radius-md);
    background: var(--color-bg-raised);
    color: var(--color-text-primary);
  }

  .pill {
    height: 36px;
    border-radius: var(--radius-full);
    background: none;
    color: var(--color-text-secondary);
  }

  select {
    flex: 1;
    min-width: 0;
    border: none;
    background: none;
    color: inherit;
    font: var(--text-body);
    appearance: none;
    outline: none;
    cursor: pointer;
  }
</style>
