<script lang="ts">
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import type { SourceConfig } from './SourceConfig';

  interface Props {
    config: SourceConfig;
    /** The device's played sound rather than what it records. */
    output: boolean;
  }

  let { config = $bindable(), output }: Props = $props();
  let channels = $state(2);
  const SILENCE = -1;

  $effect(() => {
    void call(Command.AudioDeviceChannels, { deviceId: config.deviceId, output })
      .then((count) => (channels = count))
      .catch(() => (channels = 2));
  });

  const options = $derived([
    { value: SILENCE, label: t('add.channelNone') },
    ...Array.from({ length: channels }, (_, n) => ({
      value: n,
      label: t('add.channelN', { n: n + 1 }),
    })),
  ]);
  const sides = $derived([
    { index: 0, label: t('add.channelLeft') },
    { index: 1, label: t('add.channelRight') },
  ]);

  function setSide(index: number, channel: number) {
    const map = [config.channelMap[0] ?? 0, config.channelMap[1] ?? Math.min(1, channels - 1)];
    map[index] = channel;
    config.channelMap = map;
  }
</script>

<FormRow label={t('add.downmix')}>
  <Toggle bind:checked={config.downmix} label={t('add.downmix')} />
</FormRow>
{#if !config.downmix}
  {#each sides as side (side.index)}
    <FormRow label={side.label}>
      <Select
        value={config.channelMap[side.index] ?? Math.min(side.index, channels - 1)}
        label={side.label}
        {options}
        onchange={(channel: number) => setSide(side.index, channel)}
      />
    </FormRow>
  {/each}
{/if}
