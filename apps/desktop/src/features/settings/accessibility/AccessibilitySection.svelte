<script lang="ts">
  import SectionTitle from '$src/shared/ui/SectionTitle.svelte';
  import { PERCENT } from '$src/shared/units/units';
  import SettingGroups from '../SettingGroups.svelte';
  import Slider from '$src/shared/ui/Slider.svelte';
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
  const percent = (v: number) => `${Math.round(v * PERCENT)} ${t('units.percent')}`;
  const a11y = $derived(draft.prefs.accessibility);
</script>

<SectionTitle text={t('settings.accessibility')} />
<SettingGroups>
  <SettingGroup title={t('a11y.reading')}>
    <div class="slider">
      <Slider
        label={t('a11y.uiScale')}
        value={a11y.uiScale}
        min={0.8}
        max={1.5}
        step={0.05}
        display={percent}
        onchange={(uiScale) => (draft.prefs.accessibility.uiScale = uiScale)}
      />
    </div>
    <div class="slider">
      <Slider
        label={t('a11y.chatScale')}
        value={a11y.chatScale}
        min={0.8}
        max={2}
        step={0.05}
        display={percent}
        onchange={(chatScale) => (draft.prefs.accessibility.chatScale = chatScale)}
      />
    </div>
    <FormRow layout={FormRowLayout.Setting} label={t('a11y.highContrast')}>
      <Toggle
        bind:checked={draft.prefs.accessibility.highContrast}
        label={t('a11y.highContrast')}
      />
    </FormRow>
    <FormRow layout={FormRowLayout.Setting} label={t('a11y.showFocus')}>
      <Toggle
        bind:checked={draft.prefs.accessibility.alwaysShowFocus}
        label={t('a11y.showFocus')}
      />
    </FormRow>
  </SettingGroup>
  <SettingGroup title={t('a11y.motion')}>
    <FormRow layout={FormRowLayout.Setting} label={t('a11y.reduceMotion')}>
      <Toggle
        bind:checked={draft.prefs.accessibility.reduceMotion}
        label={t('a11y.reduceMotion')}
      />
    </FormRow>
  </SettingGroup>
</SettingGroups>

<style>
  .slider {
    padding: var(--space-md) 14px;
    border-bottom: 1px solid var(--color-border-subtle);
  }
</style>
