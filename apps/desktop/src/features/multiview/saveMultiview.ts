import type { MultiviewPrefs } from '$src/shared/bindings/MultiviewPrefs';
import { prefs, savePrefs } from '../settings/prefs/prefsStore.svelte';

export async function saveMultiview(change: Partial<MultiviewPrefs>): Promise<void> {
  const current = prefs.value;
  if (!current) return;
  await savePrefs({ ...current, multiview: { ...current.multiview, ...change } });
}
