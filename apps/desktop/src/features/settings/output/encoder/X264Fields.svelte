<script lang="ts">
  import {
    Activity,
    Database,
    Gauge,
    Gem,
    Key,
    Layers2,
    SlidersHorizontal,
    Terminal,
    Wrench,
  } from '@lucide/svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { VideoEncoderSettings } from '$src/shared/bindings/VideoEncoderSettings';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { EncoderLimits } from './encoderLimits';
  import { X264_PRESETS, X264_PROFILES, X264_RATE_CONTROLS, X264_TUNES } from './x264Options';

  interface Props {
    encoder: Extract<VideoEncoderSettings, { family: 'x264' }>;
  }

  let { encoder = $bindable() }: Props = $props();
  const usesBitrate = $derived(encoder.rateControl !== 'crf');
  const usesCrf = $derived(encoder.rateControl === 'crf' || encoder.rateControl === 'vbr');
  const named = (value: string) => (value === 'none' ? t('encoder.none') : value.toLowerCase());
</script>

<FormRow layout={FormRowLayout.Setting} icon={Activity} label={t('encoder.rateControl')}>
  <Segmented
    bind:value={encoder.rateControl}
    label={t('encoder.rateControl')}
    options={X264_RATE_CONTROLS.map((rc) => ({ value: rc, label: rc.toUpperCase() }))}
  />
</FormRow>
{#if usesBitrate}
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
{#if usesCrf}
  <FormRow layout={FormRowLayout.Setting} icon={Gem} label={t('encoder.crf')}>
    <NumberField
      bind:value={encoder.crf}
      label={t('encoder.crf')}
      min={0}
      max={EncoderLimits.MaxCrf}
    />
  </FormRow>
{/if}
<FormRow layout={FormRowLayout.Setting} icon={Database} label={t('encoder.buffer')}>
  <Toggle bind:checked={encoder.useBuffer} label={t('encoder.buffer')} />
  {#if encoder.useBuffer}
    <NumberField
      bind:value={encoder.bufferKbps}
      label={t('encoder.bufferSize')}
      min={EncoderLimits.MinKbps}
      max={EncoderLimits.MaxSoftwareKbps}
      suffix={t('output.kbps')}
    />
  {/if}
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Key} label={t('encoder.keyint')}>
  <NumberField
    bind:value={encoder.keyintS}
    label={t('encoder.keyint')}
    min={0}
    max={EncoderLimits.MaxKeyintS}
    suffix={t('encoder.s')}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={SlidersHorizontal} label={t('encoder.preset')}>
  <Select
    bind:value={encoder.preset}
    label={t('encoder.preset')}
    options={X264_PRESETS.map((p) => ({ value: p, label: p }))}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Layers2} label={t('encoder.profile')}>
  <Select
    bind:value={encoder.profile}
    label={t('encoder.profile')}
    options={X264_PROFILES.map((p) => ({ value: p, label: named(p) }))}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Wrench} label={t('encoder.tune')}>
  <Select
    bind:value={encoder.tune}
    label={t('encoder.tune')}
    options={X264_TUNES.map((tune) => ({ value: tune, label: named(tune) }))}
  />
</FormRow>
<FormRow layout={FormRowLayout.Setting} icon={Terminal} label={t('encoder.options')}>
  <Field bind:value={encoder.options} label={t('encoder.options')} mono />
</FormRow>
