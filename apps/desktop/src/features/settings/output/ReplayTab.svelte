<script lang="ts">
  import { Clock, HardDrive, Power, RotateCcwClock, TextCursorInput } from '@lucide/svelte';
  import SettingGroups from '../SettingGroups.svelte';
  import Field from '$src/shared/ui/Field.svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { ReplaySettings } from '$src/shared/bindings/ReplaySettings';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { REPLAY_MAX_MEGABYTES, REPLAY_MAX_SECONDS } from './replayOptions';

  interface Props {
    replay: ReplaySettings;
  }

  let { replay = $bindable() }: Props = $props();
</script>

<SettingGroups>
  <SettingGroup icon={RotateCcwClock} title={t('output.replay')}>
    <FormRow layout={FormRowLayout.Setting} icon={Power} label={t('output.replayOn')}>
      <Toggle bind:checked={replay.enabled} label={t('output.replayOn')} />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={Clock} label={t('output.replayLength')}>
      <NumberField
        bind:value={replay.seconds}
        label={t('output.replayLength')}
        min={1}
        max={REPLAY_MAX_SECONDS}
        suffix={t('encoder.s')}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={HardDrive} label={t('output.replaySize')}>
      <NumberField
        bind:value={replay.megabytes}
        label={t('output.replaySize')}
        min={1}
        max={REPLAY_MAX_MEGABYTES}
        suffix={t('output.mb')}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={TextCursorInput} label={t('output.replayPrefix')}>
      <Field bind:value={replay.prefix} label={t('output.replayPrefix')} />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} icon={TextCursorInput} label={t('output.replaySuffix')}>
      <Field bind:value={replay.suffix} label={t('output.replaySuffix')} />
    </FormRow>
  </SettingGroup>
</SettingGroups>
