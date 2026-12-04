<script lang="ts">
  import Field from '$src/shared/ui/Field.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MediaColorRange } from '$src/shared/bindings/MediaColorRange';
  import type { MediaSettings } from '$src/shared/bindings/MediaSettings';
  import { NETWORK_INPUT_DEFAULTS } from './CONTENT_SOURCE_DEFAULTS';
  import { CONTENT_SOURCE_RANGES } from './CONTENT_SOURCE_RANGES';
  import { FILE_EXTENSIONS } from './FILE_EXTENSIONS';
  import FilePicker from '$src/shared/ui/FilePicker.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';

  interface Props {
    media: MediaSettings;
  }

  let { media = $bindable() }: Props = $props();
  const ranges: readonly { value: MediaColorRange; label: string }[] = $derived([
    { value: 'auto', label: t('media.colorRange.auto') },
    { value: 'partial', label: t('media.colorRange.partial') },
    { value: 'full', label: t('media.colorRange.full') },
  ]);

  function setLocal(local: boolean) {
    media.input = local ? { type: 'localFile', path: '' } : { ...NETWORK_INPUT_DEFAULTS };
  }
</script>

<FormRow label={t('media.localFile')}>
  <Toggle
    checked={media.input.type === 'localFile'}
    label={t('media.localFile')}
    onchange={setLocal}
  />
</FormRow>
{#if media.input.type === 'localFile'}
  <FormRow label={t('add.file')}>
    <FilePicker
      path={media.input.path}
      extensions={FILE_EXTENSIONS.media}
      onpick={(path) => (media.input = { type: 'localFile', path })}
    />
  </FormRow>
  <FormRow label={t('add.loop')}>
    <Toggle bind:checked={media.looped} label={t('add.loop')} />
  </FormRow>
  <FormRow label={t('media.speed')}>
    <NumberField
      bind:value={media.speedPercent}
      label={t('media.speed')}
      suffix={t('units.percent')}
      {...CONTENT_SOURCE_RANGES.speedPercent}
    />
  </FormRow>
{:else}
  <FormRow label={t('add.url')}>
    <Field bind:value={media.input.url} label={t('add.url')} mono />
  </FormRow>
  <FormRow label={t('media.format')}>
    <Field bind:value={media.input.format} label={t('media.format')} mono />
  </FormRow>
  <FormRow label={t('media.buffering')}>
    <NumberField
      bind:value={media.input.bufferingMb}
      label={t('media.buffering')}
      suffix={t('units.mb')}
      {...CONTENT_SOURCE_RANGES.bufferingMb}
    />
  </FormRow>
  <FormRow label={t('media.reconnectDelay')}>
    <NumberField
      bind:value={media.input.reconnectDelaySec}
      label={t('media.reconnectDelay')}
      suffix={t('units.s')}
      {...CONTENT_SOURCE_RANGES.reconnectDelaySec}
    />
  </FormRow>
  <FormRow label={t('media.seekable')}>
    <Toggle bind:checked={media.input.seekable} label={t('media.seekable')} />
  </FormRow>
  <FormRow label={t('media.ffmpegOptions')}>
    <Field bind:value={media.input.ffmpegOptions} label={t('media.ffmpegOptions')} mono />
  </FormRow>
{/if}
<FormRow label={t('media.restartOnActivate')}>
  <Toggle bind:checked={media.restartOnActivate} label={t('media.restartOnActivate')} />
</FormRow>
<FormRow label={t('media.clearOnMediaEnd')}>
  <Toggle bind:checked={media.clearOnMediaEnd} label={t('media.clearOnMediaEnd')} />
</FormRow>
<FormRow label={t('media.closeWhenInactive')}>
  <Toggle bind:checked={media.closeWhenInactive} label={t('media.closeWhenInactive')} />
</FormRow>
<FormRow label={t('media.hwDecode')}>
  <Toggle bind:checked={media.hwDecode} label={t('media.hwDecode')} />
</FormRow>
<FormRow label={t('media.colorRange')}>
  <Select bind:value={media.colorRange} label={t('media.colorRange')} options={ranges} />
</FormRow>
<FormRow label={t('content.linearAlpha')}>
  <Toggle bind:checked={media.linearAlpha} label={t('content.linearAlpha')} />
</FormRow>
