<script lang="ts">
  import {
    CalendarSync,
    CircleAlert,
    CircleCheck,
    CircleOff,
    Download,
    GitBranch,
    LoaderCircle,
    PackageCheck,
    RefreshCw,
    Search,
    Tag,
  } from '@lucide/svelte';
  import type { LucideIcon } from '@lucide/svelte';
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
  const checks: Record<CheckState, { icon: LucideIcon; label: MessageKey }> = {
    idle: { icon: Search, label: 'updates.idle' },
    available: { icon: Download, label: 'updates.downloading' },
    checking: { icon: LoaderCircle, label: 'updates.checking' },
    upToDate: { icon: CircleCheck, label: 'updates.upToDate' },
    failed: { icon: CircleAlert, label: 'updates.checkFailed' },
    disabled: { icon: CircleOff, label: 'updates.disabled' },
  };

  let { prefs = $bindable() }: Props = $props();
  const channels = [{ value: STABLE, label: t('updates.stable') }];
  const status = $derived(
    updates.check === 'available' && updates.ready
      ? {
          icon: PackageCheck,
          text: t('updates.ready', { version: updates.ready.version }),
        }
      : { icon: checks[updates.check].icon, text: t(checks[updates.check].label) },
  );
  const configured = $derived(updates.overview?.configured ?? false);

  onMount(() => {
    if (!updates.overview) void loadUpdateOverview();
  });
</script>

<SettingGroup icon={RefreshCw} title={t('updates.title')}>
  <FormRow layout={FormRowLayout.Setting} icon={CalendarSync} label={t('updates.autoCheck')}>
    <Toggle bind:checked={prefs.autoCheck} label={t('updates.autoCheck')} />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={GitBranch} label={t('updates.channel')}>
    <Select value={STABLE} label={t('updates.channel')} options={channels} disabled />
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={Tag} label={t('updates.current')}>
    <span class="version">{updates.overview?.currentVersion ?? ''}</span>
  </FormRow>
  <FormRow layout={FormRowLayout.Setting} icon={status.icon} label={status.text}>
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
