<script lang="ts">
  import {
    Activity,
    Bookmark,
    ChevronsDown,
    Clock,
    FileVideoCamera,
    Gauge,
    Power,
    Repeat,
    RotateCw,
    Timer,
  } from '@lucide/svelte';
  import SettingGroups from '../SettingGroups.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { StreamSettings } from '$src/shared/bindings/StreamSettings';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import EncoderEditor from './encoder/EncoderEditor.svelte';
  import { StreamLimits } from './streamLimits';

  interface Props {
    stream: StreamSettings;
  }

  let { stream = $bindable() }: Props = $props();
  const tracks = Array.from({ length: StreamLimits.Tracks }, (_, i) => i + 1);
</script>

<SettingGroups>
  <EncoderEditor bind:encoder={stream.encoder} streaming />
  <div class="column">
    <SettingGroup icon={RotateCw} title={t('stream.reconnect')}>
      <FormRow layout={FormRowLayout.Setting} icon={Power} label={t('stream.reconnectOn')}>
        <Toggle bind:checked={stream.reconnect.enabled} label={t('stream.reconnectOn')} />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Clock} label={t('stream.retryDelay')}>
        <NumberField
          bind:value={stream.reconnect.retryDelayS}
          label={t('stream.retryDelay')}
          min={1}
          max={StreamLimits.MaxRetryDelayS}
          suffix={t('encoder.s')}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Repeat} label={t('stream.maxRetries')}>
        <NumberField
          bind:value={stream.reconnect.maxRetries}
          label={t('stream.maxRetries')}
          min={1}
          max={StreamLimits.MaxRetries}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Gauge} label={t('stream.dynamicBitrate')}>
        <Toggle bind:checked={stream.dynamicBitrate} label={t('stream.dynamicBitrate')} />
      </FormRow>
    </SettingGroup>
    <SettingGroup icon={Timer} title={t('stream.delay')}>
      <FormRow layout={FormRowLayout.Setting} icon={Power} label={t('stream.delayOn')}>
        <Toggle bind:checked={stream.delay.enabled} label={t('stream.delayOn')} />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Clock} label={t('stream.delaySeconds')}>
        <NumberField
          bind:value={stream.delay.seconds}
          label={t('stream.delaySeconds')}
          min={1}
          max={StreamLimits.MaxDelayS}
          suffix={t('encoder.s')}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={Bookmark} label={t('stream.preserve')}>
        <Toggle bind:checked={stream.delay.preserve} label={t('stream.preserve')} />
      </FormRow>
    </SettingGroup>
    <SettingGroup icon={Activity} title={t('stream.drop')}>
      <FormRow layout={FormRowLayout.Setting} icon={ChevronsDown} label={t('output.dropB')}>
        <NumberField
          bind:value={stream.dropThresholdMs}
          label={t('output.dropB')}
          min={0}
          max={StreamLimits.MaxDropMs}
          suffix={t('units.ms')}
        />
      </FormRow>
      <FormRow layout={FormRowLayout.Setting} icon={ChevronsDown} label={t('output.dropP')}>
        <NumberField
          bind:value={stream.pframeDropThresholdMs}
          label={t('output.dropP')}
          min={0}
          max={StreamLimits.MaxDropMs}
          suffix={t('units.ms')}
        />
      </FormRow>
    </SettingGroup>
    <SettingGroup icon={FileVideoCamera} title={t('stream.vod')}>
      <FormRow layout={FormRowLayout.Setting} icon={Power} label={t('stream.vodOn')}>
        {#if stream.vod.enabled}
          <Select
            bind:value={stream.vod.track}
            label={t('stream.vodTrack')}
            options={tracks.map((n) => ({ value: n, label: t('output.trackN', { n }) }))}
          />
        {/if}
        <Toggle bind:checked={stream.vod.enabled} label={t('stream.vodOn')} />
      </FormRow>
    </SettingGroup>
  </div>
</SettingGroups>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
  }
</style>
