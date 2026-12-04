import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import { applyAccessibility } from '$src/shared/a11y/applyAccessibility';
import { setLocale, t } from '$src/shared/i18n/translator.svelte';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { studio } from '../../studio/studioStore.svelte';

export const prefs = $state<{ value: AppPrefs | null }>({ value: null });

function apply(next: AppPrefs): void {
  prefs.value = next;
  setLocale(next.locale);
  void call(Command.SetTileLabels, {
    labels: { preview: t('studio.preview'), program: t('studio.program') },
  });
  applyAccessibility(document.documentElement, next.accessibility);
}

/** Loads the app preferences once at startup and applies language, accessibility and view. */
export async function loadPrefs(): Promise<void> {
  const loaded = await call(Command.AppPrefs, {});
  apply(loaded);
  studio.studioMode = loaded.studioMode;
}

/** Saves the preferences; studio mode keeps the state it is in now, which it saves itself. */
export async function savePrefs(next: AppPrefs): Promise<void> {
  const saved = { ...next, studioMode: studio.studioMode };
  await call(Command.SetAppPrefs, { prefs: saved });
  apply(saved);
}
