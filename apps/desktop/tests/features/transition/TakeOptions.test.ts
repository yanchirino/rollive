import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TakeOptions from '$src/features/transition/TakeOptions.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';

const option = (name: string) => screen.getByRole('menuitemcheckbox', { name });
const open = () => userEvent.click(screen.getByRole('button', { name: 'Opciones de transición' }));

test('take options toggle and save the studio prefs', async () => {
  const { calls } = fakeBackend({});
  prefs.value = {
    ...DEFAULT_PREFS,
    studio: { sceneDuplication: false, editProperties: false, swapScenes: true },
  };
  render(TakeOptions);
  await open();
  expect(option('Duplicar fuentes')).toBeDisabled();
  expect(option('Intercambiar escenas')).toHaveAttribute('aria-checked', 'true');
  await userEvent.click(option('Duplicar escena'));
  await vi.waitFor(() => expect(prefs.value?.studio.sceneDuplication).toBe(true));
  await open();
  expect(option('Duplicar fuentes')).toBeEnabled();
  await userEvent.click(option('Duplicar fuentes'));
  expect(argsOf(calls, Command.SetAppPrefs).at(-1)?.prefs).toMatchObject({
    studio: { sceneDuplication: true, editProperties: true, swapScenes: true },
  });
});

test('no options before prefs load', async () => {
  prefs.value = null;
  render(TakeOptions);
  await open();
  expect(screen.queryByRole('menuitemcheckbox')).not.toBeInTheDocument();
});
