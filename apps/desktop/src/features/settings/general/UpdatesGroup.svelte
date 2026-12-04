<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '$src/shared/ui/Button.svelte';
  import Select from '$src/shared/ui/Select.svelte';
  import Toggle from '$src/shared/ui/Toggle.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { MessageKey } from '$src/shared/i18n/types';
  import type { UpdatePrefs } from '$src/shared/bindings/UpdatePrefs';
  import type { CheckState } from '../../updates/CheckState';
  import { checkForUpdate, loadUpdateOverview, updates } from '../../updates/updateStore.svelte';
  import SettingGroup from '../SettingGroup.svelte';
  import FormRow from '$src/shared/ui/FormRow.svelte';
  import { FormRowLayout } from '$src/shared/ui/FormRowLayout';

  interface Props {
    prefs: UpdatePrefs;
  }

  const STABLE = 'stable';
  const checkLabels: Record<CheckState, MessageKey | null> = {
    idle: null,
    available: null,
    checking: 'updates.checking',
    upToDate: 'updates.upToDate',
    failed: 'updates.checkFailed',
    disabled: 'updates.disabled',
  };

  let { prefs = $bindable() }: Props = $props();
  const channels = [{ value: STABLE, label: t('updates.stable') }];
  const status = $derived(checkLabels[updates.check]);
  const configured = $derived(updates.overview?.configured ?? false);

  onMount(() => {
    if (!updates.overview) void loadUpdateOverview();
  });
</script>

<SettingGroup title={t('updates.title')}>
  <FormRow layout={FormRowLayout.Setting} label={t('updates.autoCheck')}>
    <Toggle bind:checked={prefs.autoCheck} label={t('updates.autoCheck')} />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} label={t('updates.channel')}>
    <Select value={STABLE} label={t('updates.channel')} options={channels} disabled />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} label={t('updates.current')}>
    <span class="version">{updates.overview?.currentVersion ?? ''}</span>
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} label={status ? t(status) : ''}>
    <Button
      disabled={!configured || updates.check === 'checking'}
      onclick={() => void checkForUpdate()}
    >
      {t('updates.checkNow')}
    </Button>
  </FormRow>
</SettingGroup>

<style>
  .version {
    font: var(--text-mono);
  }
</style>
