<script lang="ts">
  import { Binary, Blend, Palette, Sun, SunMedium, SwatchBook } from '@lucide/svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { ColorFormat } from '$src/shared/bindings/ColorFormat';
  import type { ColorSettings } from '$src/shared/bindings/ColorSettings';
  import type { ColorSpace } from '$src/shared/bindings/ColorSpace';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { COLOR_FORMAT_NAMES, COLOR_SPACE_NAMES, NitsLimits } from './colorOptions';

  interface Props {
    color: ColorSettings;
  }

  let { color = $bindable() }: Props = $props();
  const formats = Object.keys(COLOR_FORMAT_NAMES) as ColorFormat[];
  const spaces = Object.keys(COLOR_SPACE_NAMES) as ColorSpace[];
</script>

<SettingGroup icon={SwatchBook} title={t('color.title')}>
  <FormRow layout={FormRowLayout.Setting} icon={Binary} label={t('color.format')}>
    <Select
      bind:value={color.format}
      label={t('color.format')}
      options={formats.map((f) => ({ value: f, label: COLOR_FORMAT_NAMES[f] }))}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Palette} label={t('color.space')}>
    <Select
      bind:value={color.space}
      label={t('color.space')}
      options={spaces.map((s) => ({ value: s, label: COLOR_SPACE_NAMES[s] }))}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Blend} label={t('color.range')}>
    <Segmented
      bind:value={color.range}
      label={t('color.range')}
      options={[
        { value: 'partial', label: t('color.partial') },
        { value: 'full', label: t('color.full') },
      ]}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Sun} label={t('color.sdrWhite')}>
    <NumberField
      bind:value={color.sdrWhiteNits}
      label={t('color.sdrWhite')}
      min={NitsLimits.MinSdrWhite}
      max={NitsLimits.MaxSdrWhite}
      suffix={t('color.nits')}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={SunMedium} label={t('color.hdrPeak')}>
    <NumberField
      bind:value={color.hdrPeakNits}
      label={t('color.hdrPeak')}
      min={NitsLimits.MinHdrPeak}
      max={NitsLimits.MaxHdrPeak}
      suffix={t('color.nits')}
    />
  </FormRow>
</SettingGroup>
