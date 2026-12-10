import { render, screen } from '@testing-library/svelte';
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
  notes: [],
};

function backend({ autoCheck = true, download = (): null => null } = {}) {
  setups.active = null;
  return appBackend(null, {
    ['app_prefs']: () => ({ ...DEFAULT_PREFS, updates: { autoCheck } }),
    ['update_overview']: () => ({ currentVersion: '1.4.2', configured: true }),
    ['check_for_update']: () => available,
    ['download_update']: download,
    ['install_update']: () => null,
  });
}

const count = (calls: { command: string }[], name: string) =>
  calls.filter((c) => c.command === name).length;

afterEach(() => {
  vi.useRealTimers();
  updates.ready = null;
  updates.overview = null;
  updates.check = 'idle';
  streaming.active = false;
  recording.active = false;
});

test('a downloaded update shows the header button, which installs it', async () => {
  const { calls } = backend();
  render(UpdateButton);
  expect(screen.queryByRole('button', { name: 'Actualizar' })).toBeNull();
  await checkForUpdate();
  const button = await screen.findByRole('button', { name: 'Actualizar' });
  expect(count(calls, 'download_update')).toBe(1);
  await userEvent.click(button);
  expect(count(calls, 'install_update')).toBe(1);
});

test('the button waits for the broadcast or recording to end', async () => {
  backend();
  render(UpdateButton);
  await checkForUpdate();
  const button = await screen.findByRole('button', { name: 'Actualizar' });
  streaming.active = true;
  await vi.waitFor(() => expect(button).toBeDisabled());
  streaming.active = false;
  recording.active = true;
  await vi.waitFor(() => expect(button).toBeDisabled());
  recording.active = false;
  await vi.waitFor(() => expect(button).toBeEnabled());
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
