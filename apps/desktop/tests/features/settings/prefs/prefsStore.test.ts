import { loadPrefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { setLocale } from '$src/shared/i18n/translator.svelte';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';

test('loading prefs sends the multiview tile labels in their language', async () => {
  const { calls } = fakeBackend({
    ['app_prefs']: () => ({ ...DEFAULT_PREFS, locale: 'en' }),
  });
  await loadPrefs();
  expect(argsOf(calls, 'set_tile_labels')).toEqual([
    { labels: { preview: 'Preview', program: 'Program' } },
  ]);
  setLocale('es');
});
