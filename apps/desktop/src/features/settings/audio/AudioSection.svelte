<script lang="ts">
  import { AudioLines, Gauge, Headphones, Speaker, TrendingDown, Zap } from '@lucide/svelte';
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { labelledOptions } from '$src/shared/i18n/labelledOptions';
  import SettingGroups from '../SettingGroups.svelte';
  import Segmented from '$src/shared/ui/Segmented.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import OutputDeviceSelect from '$src/shared/audio/OutputDeviceSelect.svelte';
  import type { MeterDecay } from '$src/shared/bindings/MeterDecay';
  import type { PeakMeter } from '$src/shared/bindings/PeakMeter';
  import type { MessageKey } from '$src/shared/i18n/types';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { SettingsDraft } from '../SettingsDraft';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';

  interface Props {
    draft: SettingsDraft;
  }

  let { draft = $bindable() }: Props = $props();
  const peakMeters: readonly { value: PeakMeter; label: MessageKey }[] = [
    { value: 'sample', label: 'settingsAudio.peakMeter.sample' },
    { value: 'truePeak', label: 'settingsAudio.peakMeter.truePeak' },
  ];
  const meterDecays: readonly { value: MeterDecay; label: MessageKey }[] = [
    { value: 'fast', label: 'settingsAudio.meterDecay.fast' },
    { value: 'medium', label: 'settingsAudio.meterDecay.medium' },
    { value: 'slow', label: 'settingsAudio.meterDecay.slow' },
  ];
</script>

<SectionTitle text={t('settings.audio')} />
<SettingGroups>
  <SettingGroup icon={Headphones} title={t('settingsAudio.monitoring')}>
    <FormRow layout={FormRowLayout.Setting} icon={Speaker} label={t('settingsAudio.monitorDevice')}>
      <OutputDeviceSelect
        value={draft.prefs.monitorDevice}
        label={t('settingsAudio.monitorDevice')}
        onchange={(device) => (draft.prefs.monitorDevice = device)}
      />
    </FormRow>
  </SettingGroup>
  <SettingGroup icon={AudioLines} title={t('settingsAudio.meters')}>
    <FormRow layout={FormRowLayout.Setting} icon={Gauge} label={t('settingsAudio.peakMeter')}>
      <Segmented
        bind:value={draft.audio.peakMeter}
        label={t('settingsAudio.peakMeter')}
        options={labelledOptions(peakMeters)}
      />
    </FormRow>
    <FormRow
      layout={FormRowLayout.Setting}
      icon={TrendingDown}
      label={t('settingsAudio.meterDecay')}
    >
      <Select
        bind:value={draft.audio.meterDecay}
        label={t('settingsAudio.meterDecay')}
        options={labelledOptions(meterDecays)}
      />
    </FormRow>
  </SettingGroup>
  <SettingGroup icon={Zap} title={t('settingsAudio.latency')}>
    <FormRow layout={FormRowLayout.Setting} icon={Zap} label={t('settingsAudio.lowLatency')}>
      <Toggle bind:checked={draft.audio.lowLatency} label={t('settingsAudio.lowLatency')} />
    </FormRow>
  </SettingGroup>
</SettingGroups>
