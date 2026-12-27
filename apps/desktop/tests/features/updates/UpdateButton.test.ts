import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import UpdateButton from '$src/features/updates/UpdateButton.svelte';
import { checkForUpdate, updates } from '$src/features/updates/updateStore.svelte';
import { streaming } from '$src/features/streaming/streamingStore.svelte';
import { recording } from '$src/features/recording/recordingStore.svelte';
import { appBackend } from '$tests/support/appBackend';
import { DEFAULT_PREFS } from '$tests/support/backend';
import { setups } from '$src/features/setups/setupStore.svelte';

const HOUR_MS = 60 * 60 * 1000;

const available = {
  state: 'available',
  version: '1.5.0',
  currentVersion: '1.4.2',
  notes:
    '## Novedades\n- Formato **vertical**\n[Cambios](https://github.com/yanchirino/rollive/compare/a...b)',
  publishedAt: Date.UTC(2026, 11, 27, 12),
};

function backend({
  autoCheck = true,
  download = (): number => 1024 * 1024 * 3,
  install = (): null => null,
} = {}) {
  setups.active = null;
  return appBackend(null, {
    ['app_prefs']: () => ({ ...DEFAULT_PREFS, updates: { autoCheck } }),
    ['update_overview']: () => ({ currentVersion: '1.4.2', configured: true }),
    ['check_for_update']: () => available,
    ['download_update']: download,
    ['install_update']: install,
    ['plugin:opener|open_url']: () => null,
  });
}

const count = (calls: { command: string }[], name: string) =>
  calls.filter((c) => c.command === name).length;

afterEach(() => {
  vi.useRealTimers();
  updates.ready = null;
  updates.confirming = false;
  updates.failed = false;
  updates.overview = null;
  updates.check = 'idle';
  streaming.active = false;
  recording.active = false;
});

/** The app with a downloaded update and its confirmation open. */
async function confirming(options: Parameters<typeof backend>[0] = {}) {
  const { calls } = backend({ autoCheck: false, ...options });
  render(App);
  render(UpdateButton);
  await checkForUpdate();
  await userEvent.click(await screen.findByRole('button', { name: 'Actualizar' }));
  const dialog = within(await screen.findByRole('dialog', { name: 'Actualizar Rollive' }));
  return { calls, dialog, install: dialog.getByRole('button', { name: 'Actualizar y reiniciar' }) };
}

test('the header button asks before installing and Más tarde leaves everything as it was', async () => {
  const { calls, dialog } = await confirming();
  expect(count(calls, 'download_update')).toBe(1);
  expect(count(calls, 'install_update')).toBe(0);
  for (const shown of ['1.4.2', '1.5.0', '27 de diciembre de 2026 · 3.0 MB', 'Firma verificada']) {
    expect(dialog.getByText(shown)).toBeInTheDocument();
  }
  await userEvent.click(dialog.getByRole('button', { name: 'Más tarde' }));
  expect(screen.queryByRole('dialog', { name: 'Actualizar Rollive' })).toBeNull();
  expect(screen.getByRole('button', { name: 'Actualizar' })).toBeInTheDocument();
  expect(count(calls, 'install_update')).toBe(0);
});

test('confirming installs the update', async () => {
  const { calls, install } = await confirming();
  await userEvent.click(install);
  expect(count(calls, 'install_update')).toBe(1);
});

test('the notes are rendered and open their links', async () => {
  const { calls, dialog } = await confirming();
  expect(dialog.getByRole('heading', { name: 'Novedades', level: 4 })).toBeInTheDocument();
  expect(dialog.getByText('vertical').tagName).toBe('STRONG');
  await userEvent.click(dialog.getByRole('button', { name: 'Cambios' }));
  expect(calls.at(-1)).toMatchObject({
    command: 'plugin:opener|open_url',
    args: { url: 'https://github.com/yanchirino/rollive/compare/a...b' },
  });
});

test('installing waits for the broadcast or recording to end', async () => {
  const { install } = await confirming();
  streaming.active = true;
  expect(await screen.findByRole('alert')).toHaveTextContent('Termina la emisión o la grabación');
  expect(install).toBeDisabled();
  streaming.active = false;
  recording.active = true;
  await vi.waitFor(() => expect(install).toBeDisabled());
  recording.active = false;
  await vi.waitFor(() => expect(install).toBeEnabled());
  expect(screen.queryByRole('alert')).toBeNull();
});

test('a failed installation says so and can be tried again', async () => {
  const { install } = await confirming({
    install: () => {
      throw new Error('disk full');
    },
  });
  await userEvent.click(install);
  expect(await screen.findByRole('alert')).toHaveTextContent('No se pudo instalar');
  expect(install).toBeEnabled();
});

test('a failed download shows nothing and reports the check as failed', async () => {
  backend({
    download: () => {
      throw new Error('offline');
    },
  });
  render(App);
  await vi.waitFor(() => expect(updates.check).toBe('failed'));
  expect(screen.queryByRole('button', { name: 'Actualizar' })).toBeNull();
});

test('checks again every hour', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { calls } = backend();
  render(App);
  await vi.waitFor(() => expect(count(calls, 'check_for_update')).toBe(1));
  await vi.advanceTimersByTimeAsync(HOUR_MS);
  expect(count(calls, 'check_for_update')).toBe(2);
});

test('no check when the user turned it off', async () => {
  const { calls } = backend({ autoCheck: false });
  render(App);
  await vi.waitFor(() => expect(count(calls, 'update_overview')).toBe(1));
  expect(count(calls, 'check_for_update')).toBe(0);
});
