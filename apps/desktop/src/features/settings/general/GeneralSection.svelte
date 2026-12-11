<script lang="ts">
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import SettingGroups from '../SettingGroups.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { Locale } from '$src/shared/bindings/Locale';
  import type { SettingsDraft } from '../SettingsDraft';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';
  import UpdatesGroup from './UpdatesGroup.svelte';
  import FeaturedGroup from './FeaturedGroup.svelte';

  interface Props {
    draft: SettingsDraft;
  }

  let { draft = $bindable() }: Props = $props();
  const locales: readonly { value: Locale; label: string }[] = [
    { value: 'es', label: 'Español' },
    { value: 'en', label: 'English' },
  ];
</script>

<SectionTitle text={t('settings.general')} />
<SettingGroups>
  <SettingGroup title={t('general.appearance')}>
    <FormRow layout={FormRowLayout.Setting} label={t('general.language')}>
      <Select bind:value={draft.prefs.locale} label={t('general.language')} options={locales} />
    </FormRow>
  </SettingGroup>
  <FeaturedGroup bind:prefs={draft.prefs.featured} />
  <UpdatesGroup bind:prefs={draft.prefs.updates} />
</SettingGroups>
