<script lang="ts">
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { CaptureMethod } from './CaptureMethod';
  import type { SourceConfig } from './SourceConfig';
  import type { DeviceOption } from './DeviceOption';
  import { applicationOptions, displayOptions, windowOptions } from './devices';

  interface Props {
    config: SourceConfig;
  }

  let { config = $bindable() }: Props = $props();
  let displays = $state<DeviceOption[]>([]);
  let windows = $state<DeviceOption[]>([]);
  let applications = $state<DeviceOption[]>([]);

  const methods = $derived<{ value: CaptureMethod; label: string }[]>([
    { value: 'display', label: t('add.method.display') },
    { value: 'window', label: t('add.method.window') },
    { value: 'application', label: t('add.method.application') },
  ]);
  const pick = (list: DeviceOption[], value: string) =>
    list.some((d) => d.value === value) ? value : (list[0]?.value ?? '');

  // A saved target that is still available stays chosen; otherwise the first one is.
  $effect(() => {
    const method = config.captureMethod;
    if (method === 'window') {
      void windowOptions(config.showHidden, config.showEmptyNames).then((list) => {
        windows = list;
        config.deviceId = pick(list, config.deviceId);
      });
    } else {
      void displayOptions().then((list) => {
        displays = list;
        config.deviceId = pick(list, config.deviceId);
      });
    }
    if (method === 'application') {
      void applicationOptions().then((list) => {
        applications = list;
        config.app = pick(list, config.app);
      });
    }
  });
</script>

<FormRow label={t('add.method')}>
  <Segmented bind:value={config.captureMethod} label={t('add.method')} options={methods} />
</FormRow>
{#if config.captureMethod === 'window'}
  <FormRow label={t('add.windowField')}>
    <Select bind:value={config.deviceId} label={t('add.windowField')} options={windows} />
  </FormRow>
{:else}
  <FormRow label={t('add.screen')}>
    <Select bind:value={config.deviceId} label={t('add.screen')} options={displays} />
  </FormRow>
{/if}
{#if config.captureMethod === 'application'}
  <FormRow label={t('add.application')}>
    <Select bind:value={config.app} label={t('add.application')} options={applications} />
  </FormRow>
{/if}
<FormRow label={t('add.showCursor')}>
  <Toggle bind:checked={config.showCursor} label={t('add.showCursor')} />
</FormRow>
{#if config.captureMethod === 'display'}
  <FormRow label={t('add.hideRollive')}>
    <Toggle bind:checked={config.hideRollive} label={t('add.hideRollive')} />
  </FormRow>
{:else}
  <FormRow label={t('add.showHidden')}>
    <Toggle bind:checked={config.showHidden} label={t('add.showHidden')} />
  </FormRow>
{/if}
{#if config.captureMethod === 'window'}
  <FormRow label={t('add.showEmptyNames')}>
    <Toggle bind:checked={config.showEmptyNames} label={t('add.showEmptyNames')} />
  </FormRow>
{/if}
