import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import UpdatesGroup from '$src/features/settings/general/UpdatesGroup.svelte';
import { dismissUpdate, updates } from '$src/features/updates/updateStore.svelte';
import type { UpdateStatus } from '$src/shared/bindings/UpdateStatus';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';

function backend(configured: boolean, status: UpdateStatus) {
  return fakeBackend({
    [Command.UpdateOverview]: () => ({ currentVersion: '1.4.2', configured }),
    [Command.CheckForUpdate]: () => status,
  });
}

afterEach(() => {
  dismissUpdate();
  updates.overview = null;
  updates.check = 'idle';
});

test('shows the version and checks on demand', async () => {
  backend(true, { state: 'upToDate' });
  const prefs = { autoCheck: true };
  render(UpdatesGroup, { prefs });
  expect(await screen.findByText('1.4.2')).toBeInTheDocument();
  expect(screen.getByLabelText('Canal')).toBeDisabled();
  await userEvent.click(screen.getByRole('button', { name: 'Buscar ahora' }));
  expect(await screen.findByText('Rollive está al día')).toBeInTheDocument();
  await userEvent.click(
    screen.getByRole('switch', { name: 'Buscar actualizaciones automáticamente' }),
  );
  expect(prefs.autoCheck).toBe(false);
});

test('a failed check says so and a found update opens the offer', async () => {
  backend(true, { state: 'failed' });
  render(UpdatesGroup, { prefs: { autoCheck: true } });
  const check = await screen.findByRole('button', { name: 'Buscar ahora' });
  await vi.waitFor(() => expect(check).toBeEnabled());
  await userEvent.click(check);
  expect(await screen.findByText('No se pudo comprobar')).toBeInTheDocument();
  backend(true, { state: 'available', version: '2.0.0', currentVersion: '1.4.2', notes: [] });
  await userEvent.click(check);
  expect(updates.offer).toEqual({ version: '2.0.0', currentVersion: '1.4.2', notes: [] });
});

test('without a signing key updates stay off', async () => {
  backend(false, { state: 'disabled' });
  render(UpdatesGroup, { prefs: { autoCheck: true } });
  expect(await screen.findByText('Desactivadas: falta la clave de firma')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Buscar ahora' })).toBeDisabled();
});
