<script lang="ts">
  import { onMount } from 'svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import { Command } from '$src/shared/ipc/Command';
  import { call } from '$src/shared/ipc/call';
  import type { EncoderId } from '$src/shared/bindings/EncoderId';
  import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
  import SettingGroup from '../../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import HardwareFields from './HardwareFields.svelte';
  import ProResFields from './ProResFields.svelte';
  import VideoToolboxFields from './VideoToolboxFields.svelte';
  import X264Fields from './X264Fields.svelte';
  import { encoderIdOf } from './encoderIdOf';
  import { isStreamable } from './isStreamable';

  interface Props {
    encoder: VideoEncoderSettings;
    streaming: boolean;
  }

  let { encoder = $bindable(), streaming }: Props = $props();
  let available = $state<EncoderId[]>([]);
  const current = $derived(encoderIdOf(encoder));
  const ids = $derived([...new Set([...available, current])]);

  onMount(() => {
    void call(Command.VideoEncoders, {}).then((list) => {
      available = streaming ? list.filter(isStreamable) : list;
    });
  });

  async function choose(id: EncoderId) {
    encoder = await call(Command.EncoderDefaults, { id });
  }
</script>

<SettingGroup title={t('encoder.title')}>
  <FormRow layout={FormRowLayout.Setting} label={t('encoder.encoder')}>
    <Select
      value={current}
      label={t('encoder.encoder')}
      options={ids.map((id) => ({ value: id, label: t(`encoder.id.${id}`) }))}
      onchange={choose}
    />
  </FormRow>
  {#if encoder.family === 'x264'}
    <X264Fields bind:encoder />
  {:else if encoder.family === 'videoToolbox'}
    <VideoToolboxFields bind:encoder />
  {:else if encoder.family === 'proRes'}
    <ProResFields bind:encoder />
  {:else}
    <HardwareFields bind:encoder />
  {/if}
</SettingGroup>
