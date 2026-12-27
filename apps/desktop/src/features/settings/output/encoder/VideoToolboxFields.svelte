<script lang="ts">
  import {
    Activity,
    ArrowUpToLine,
    Gauge,
    Gem,
    Images,
    Key,
    Layers2,
    Lock,
    ScanEye,
    Timer,
  } from '@lucide/svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { CODEC_PROFILE_NAMES, CODEC_PROFILES } from './codecProfiles';
  import { EncoderLimits } from './encoderLimits';
  import { SPATIAL_AQ, VT_RATE_CONTROLS } from './hardwareOptions';

  interface Props {
    encoder: Extract<VideoEncoderSettings, { family: 'videoToolbox' }>;
  }

  let { encoder = $bindable() }: Props = $props();
</script>

<FormRow layout={FormRowLayout.Setting} icon={Activity} label={t('encoder.rateControl')}>
  <Segmented
    bind:value={encoder.rateControl}
    label={t('encoder.rateControl')}
    options={VT_RATE_CONTROLS.map((rc) => ({ value: rc, label: rc.toUpperCase() }))}
  />
</FormRow>
{#if encoder.rateControl === 'crf'}
  <FormRow layout={FormRowLayout.Setting} icon={Gem} label={t('encoder.qualityLevel')}>
    <NumberField
      bind:value={encoder.quality}
      label={t('encoder.qualityLevel')}
      min={0}
      max={EncoderLimits.MaxQuality}
    />
  </FormRow>
{:else}
  <FormRow layout={FormRowLayout.Setting} icon={Gauge} label={t('encoder.bitrate')}>
    <NumberField
      bind:value={encoder.bitrateKbps}
      label={t('encoder.bitrate')}
      min={EncoderLimits.MinKbps}
      max={EncoderLimits.MaxSoftwareKbps}
      suffix={t('output.kbps')}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Setting} icon={Lock} label={t('encoder.limitBitrate')}>
  <Toggle bind:checked={encoder.limitBitrate} label={t('encoder.limitBitrate')} />
</FormRow>
{#if encoder.limitBitrate}
  <FormRow layout={FormRowLayout.Setting} icon={ArrowUpToLine} label={t('encoder.maxBitrate')}>
    <NumberField
      bind:value={encoder.maxBitrateKbps}
      label={t('encoder.maxBitrate')}
      min={EncoderLimits.MinKbps}
      max={EncoderLimits.MaxSoftwareKbps}
      suffix={t('output.kbps')}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Timer} label={t('encoder.window')}>
    <NumberField
      bind:value={encoder.maxBitrateWindowMs}
      label={t('encoder.window')}
      min={EncoderLimits.MinWindowMs}
      max={EncoderLimits.MaxWindowMs}
      suffix={t('units.ms')}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Setting} icon={Key} label={t('encoder.keyint')}>
  <NumberField
    bind:value={encoder.keyintS}
    label={t('encoder.keyint')}
    min={0}
    max={EncoderLimits.MaxKeyintS}
    suffix={t('encoder.s')}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Layers2} label={t('encoder.profile')}>
  <Select
    bind:value={encoder.profile}
    label={t('encoder.profile')}
    options={CODEC_PROFILES[encoder.codec].map((p) => ({
      value: p,
      label: CODEC_PROFILE_NAMES[p],
    }))}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Images} label={t('encoder.bframes')}>
  <Toggle bind:checked={encoder.bframes} label={t('encoder.bframes')} />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={ScanEye} label={t('encoder.spatialAq')}>
  <Select
    bind:value={encoder.spatialAq}
    label={t('encoder.spatialAq')}
    options={labelledOptions(SPATIAL_AQ)}
  />
</FormRow>
