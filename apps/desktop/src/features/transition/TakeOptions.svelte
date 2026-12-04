<script lang="ts">
  import { ChevronDown } from '@lucide/svelte';
  import Menu from '$src/shared/ui/Menu.svelte';
  import { t } from '$src/shared/i18n/translator.svelte';
  import type { StudioPrefs } from '$src/shared/bindings/StudioPrefs';
  import { prefs, savePrefs } from '../settings/prefs/prefsStore.svelte';

  const studio = $derived(prefs.value?.studio);

  function toggle(key: keyof StudioPrefs) {
    const current = prefs.value;
    if (!current) return;
    void savePrefs({ ...current, studio: { ...current.studio, [key]: !current.studio[key] } });
  }

  const items = $derived(
    studio
      ? [
          {
            label: t('transition.duplicateScene'),
            checked: studio.sceneDuplication,
            onselect: () => toggle('sceneDuplication'),
          },
          {
            label: t('transition.duplicateSources'),
            checked: studio.editProperties,
            disabled: !studio.sceneDuplication,
            onselect: () => toggle('editProperties'),
          },
          {
            label: t('transition.swapScenes'),
            checked: studio.swapScenes,
            onselect: () => toggle('swapScenes'),
          },
        ]
      : [],
  );
</script>

<Menu label={t('transition.takeOptions')} icon={ChevronDown} {items} />
