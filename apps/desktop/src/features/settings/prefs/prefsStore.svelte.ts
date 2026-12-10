import { operate } from '$src/shared/ipc/operate';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import { applyAccessibility } from '$src/shared/a11y/applyAccessibility';
import { setLocale, t } from '$src/shared/i18n/translator.svelte';
import { studio } from '../../studio/studioStore.svelte';

export const prefs = $state<{ value: AppPrefs | null }>({ value: null });

function apply(next: AppPrefs): void {
  prefs.value = next;
  setLocale(next.locale);
  void operate('set_tile_labels', {
    labels: { preview: t('studio.preview'), program: t('studio.program') },
  });
  applyAccessibility(document.documentElement, next.accessibility);
}

/** Loads the app preferences once at startup and applies language, accessibility and view. */
export async function loadPrefs(): Promise<void> {
  const loaded = await operate('app_prefs', {});
  apply(loaded);
  studio.studioMode = loaded.studioMode;
}

/** Saves the preferences; studio mode keeps the state it is in now, which it saves itself. */
export async function savePrefs(next: AppPrefs): Promise<void> {
  const saved = { ...next, studioMode: studio.studioMode };
  await operate('set_app_prefs', { prefs: saved });
  apply(saved);
}
