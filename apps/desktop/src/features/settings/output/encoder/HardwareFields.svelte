<script lang="ts">
  import {
    Activity,
    ArrowUpToLine,
    Gauge,
    Gem,
    Images,
    Key,
    Layers2,
    SlidersHorizontal,
  } from '@lucide/svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { HardwareEncoder } from './HardwareEncoder';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { CODEC_PROFILE_NAMES, CODEC_PROFILES } from './codecProfiles';
  import { EncoderLimits } from './encoderLimits';
  import { HARDWARE_RATE_CONTROLS, NVENC_PRESETS, SPEED_PRESETS } from './hardwareOptions';

  interface Props {
    encoder: HardwareEncoder;
  }

  let { encoder = $bindable() }: Props = $props();
</script>

{#if encoder.family === 'nvenc'}
  <FormRow layout={FormRowLayout.Setting} icon={SlidersHorizontal} label={t('encoder.preset')}>
    <Select
      bind:value={encoder.preset}
      label={t('encoder.preset')}
      options={NVENC_PRESETS.map((p) => ({ value: p, label: p.toUpperCase() }))}
    />
  </FormRow>
{:else if encoder.family !== 'vaapi'}
  <FormRow layout={FormRowLayout.Setting} icon={SlidersHorizontal} label={t('encoder.preset')}>
    <Select
      bind:value={encoder.preset}
      label={t('encoder.preset')}
      options={labelledOptions(SPEED_PRESETS)}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Setting} icon={Activity} label={t('encoder.rateControl')}>
  <Segmented
    bind:value={encoder.rateControl}
    label={t('encoder.rateControl')}
    options={HARDWARE_RATE_CONTROLS.map((rc) => ({ value: rc, label: rc.toUpperCase() }))}
  />
</FormRow>
{#if encoder.rateControl === 'cqp'}
  <FormRow layout={FormRowLayout.Setting} icon={Gem} label={t('encoder.cqp')}>
    <NumberField
      bind:value={encoder.cqp}
      label={t('encoder.cqp')}
      min={EncoderLimits.MinCqp}
      max={EncoderLimits.MaxCqp}
    />
  </FormRow>
{:else}
  <FormRow layout={FormRowLayout.Setting} icon={Gauge} label={t('encoder.bitrate')}>
    <NumberField
      bind:value={encoder.bitrateKbps}
      label={t('encoder.bitrate')}
      min={EncoderLimits.MinKbps}
      max={EncoderLimits.MaxHardwareKbps}
      suffix={t('output.kbps')}
    />
  </FormRow>
{/if}
{#if encoder.rateControl === 'vbr'}
  <FormRow layout={FormRowLayout.Setting} icon={ArrowUpToLine} label={t('encoder.maxBitrate')}>
    <NumberField
      bind:value={encoder.maxBitrateKbps}
      label={t('encoder.maxBitrate')}
      min={EncoderLimits.MinKbps}
      max={EncoderLimits.MaxHardwareKbps}
      suffix={t('output.kbps')}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Setting} icon={Key} label={t('encoder.keyint')}>
  <NumberField
    bind:value={encoder.keyintS}
    label={t('encoder.keyint')}
    min={0}
    max={EncoderLimits.MaxHardwareKeyintS}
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
  <NumberField
    bind:value={encoder.bframes}
    label={t('encoder.bframes')}
    min={0}
    max={EncoderLimits.MaxBframes}
  />
</FormRow>
