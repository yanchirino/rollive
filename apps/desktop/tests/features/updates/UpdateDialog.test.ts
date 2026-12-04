import { AppEvent } from '$src/shared/bindings/AppEvent';
import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import { dismissUpdate, updates } from '$src/features/updates/updateStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { appBackend } from '$tests/support/appBackend';
import { DEFAULT_PREFS } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';
import { setups } from '$src/features/setups/setupStore.svelte';
import { PluginCommand } from '$tests/support/PluginCommand';

const available = {
  state: 'available',
  version: '1.5.0',
  currentVersion: '1.4.2',
  notes: ['Transiciones de barrido', 'Proyectores en ventana'],
};

interface Install {
  resolve: () => void;
  reject: () => void;
}

function backend(autoCheck = true) {
  setups.active = null;
  const installs: Install[] = [];
  const handlers: number[] = [];
  const { calls } = appBackend(null, {
    [Command.AppPrefs]: () => ({ ...DEFAULT_PREFS, updates: { autoCheck } }),
    [Command.UpdateOverview]: () => ({ currentVersion: '1.4.2', configured: true }),
    [Command.CheckForUpdate]: () => available,
    [Command.InstallUpdate]: () =>
      new Promise<null>((resolve, reject) => {
        installs.push({ resolve: () => resolve(null), reject: () => reject(new Error('x')) });
      }),
    [Command.CancelUpdate]: () => null,
    [PluginCommand.EventListen]: (args) => {
      handlers.push(Number(args.handler));
      return handlers.length;
    },
  });
  return { calls, installs, handlers };
}

afterEach(() => {
  dismissUpdate();
  updates.progress = null;
  updates.overview = null;
  updates.check = 'idle';
});

test('the startup check offers the new version with its notes', async () => {
  const { calls } = backend();
  render(App);
  expect(await screen.findByRole('dialog', { name: 'Actualización disponible' })).toBeVisible();
  expect(screen.getByRole('heading', { name: 'Rollive 1.5.0' })).toBeInTheDocument();
  expect(screen.getByText('1.4.2 → 1.5.0')).toBeInTheDocument();
  expect(screen.getByText('Proyectores en ventana')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Más tarde' }));
  expect(screen.queryByRole('dialog', { name: 'Actualización disponible' })).toBeNull();
  expect(calls.some((c) => c.command === Command.InstallUpdate)).toBe(false);
});

test('installing shows the download and can be cancelled or fail', async () => {
  const { calls, installs, handlers } = backend();
  render(App);
  const dialog = within(await screen.findByRole('dialog', { name: 'Actualización disponible' }));
  await userEvent.click(dialog.getByRole('button', { name: 'Instalar y reiniciar' }));
  expect(await screen.findByRole('progressbar')).toHaveAttribute('aria-valuenow', '0');
  emitEvent(handlers.at(-1) ?? 0, AppEvent['update-progress'], {
    downloaded: 38_200_000,
    total: 61_600_000,
  });
  expect(await screen.findByText('62 %')).toBeInTheDocument();
  expect(screen.getByText('38,2 / 61,6 MB')).toBeInTheDocument();
  expect(dialog.getByRole('button', { name: 'Instalar y reiniciar' })).toBeDisabled();
  await userEvent.click(dialog.getByRole('button', { name: 'Cancelar' }));
  expect(calls.some((c) => c.command === Command.CancelUpdate)).toBe(true);
  installs.at(-1)?.reject();
  expect(await dialog.findByRole('button', { name: 'Más tarde' })).toBeInTheDocument();
  expect(screen.queryByRole('alert')).toBeNull();
  await userEvent.click(dialog.getByRole('button', { name: 'Instalar y reiniciar' }));
  installs.at(-1)?.reject();
  expect(await screen.findByRole('alert')).toHaveTextContent(
    'No se pudo instalar la actualización',
  );
});

test('no automatic check when the user turned it off', async () => {
  const { calls } = backend(false);
  render(App);
  await vi.waitFor(() =>
    expect(calls.some((c) => c.command === Command.UpdateOverview)).toBe(true),
  );
  expect(calls.some((c) => c.command === Command.CheckForUpdate)).toBe(false);
});
