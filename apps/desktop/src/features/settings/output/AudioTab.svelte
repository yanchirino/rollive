<script lang="ts">
  import { AudioLines, Disc, Radio } from '@lucide/svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { RecordingSettings } from '$src/shared/bindings/RecordingSettings';
  import type { StreamSettings } from '$src/shared/bindings/StreamSettings';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { AUDIO_KBPS } from './audioBitrates';

  interface Props {
    recording: RecordingSettings;
    stream: StreamSettings;
    streaming: boolean;
  }

  let { recording = $bindable(), stream = $bindable(), streaming }: Props = $props();
  const options = $derived(
    AUDIO_KBPS.map((k) => ({ value: k, label: t('output.kbpsValue', { k }) })),
  );
</script>

<SettingGroup icon={AudioLines} title={t('output.audio')}>
  <FormRow layout={FormRowLayout.Setting} icon={Disc} label={t('output.audioRecording')}>
    <Select bind:value={recording.audioKbps} label={t('output.audioRecording')} {options} />
  </FormRow>
  {#if streaming}
    <FormRow layout={FormRowLayout.Setting} icon={Radio} label={t('output.audioStream')}>
      <Select bind:value={stream.audioKbps} label={t('output.audioStream')} {options} />
    </FormRow>
  {/if}
</SettingGroup>
