<script lang="ts">
  import { Clock, MessageSquareQuote, Pin } from '@lucide/svelte';
  import NumberField from '$src/shared/ui/NumberField.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { FeaturedPrefs } from '$src/shared/bindings/FeaturedPrefs';
  import SettingGroup from '../SettingGroup.svelte';

  interface Props {
    prefs: FeaturedPrefs;
  }

  let { prefs = $bindable() }: Props = $props();
  const SECONDS_RANGE = { min: 1, max: 600 } as const;
</script>

<SettingGroup icon={MessageSquareQuote} title={t('featured.title')}>
  <FormRow layout={FormRowLayout.Setting} icon={Clock} label={t('featured.duration')}>
    <NumberField
      bind:value={prefs.seconds}
      label={t('featured.duration')}
      suffix={t('units.s')}
      disabled={prefs.untilRemoved}
      {...SECONDS_RANGE}
    />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Pin} label={t('featured.untilRemoved')}>
    <Toggle bind:checked={prefs.untilRemoved} label={t('featured.untilRemoved')} />
  </FormRow>
</SettingGroup>
