import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SetupsManager from '$src/features/setups/SetupsManager.svelte';
import { loadSetups } from '$src/features/setups/setupStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { guestSettings, setup, summary } from '$tests/support/fixtures';

function backend(confirmDelete = true) {
  return fakeBackend({
    [Command.ActiveSetup]: () => setup('Podcast'),
    [Command.ListSetups]: () => [summary('Podcast'), summary('Tutorial')],
    [Command.ActivateSetup]: (args) => setup(String(args.name)),
    [Command.CreateSetup]: (args) => setup(String(args.name)),
    [Command.DuplicateSetup]: () => setup('Podcast copia'),
    [Command.ImportSetup]: () => setup('Importado'),
    [Command.ExportSetup]: () => null,
    [PluginCommand.DialogOpen]: () => '/tmp/in.rollive',
    [PluginCommand.DialogSave]: () => '/tmp/out.rollive',
    [PluginCommand.DialogMessage]: () => (confirmDelete ? 'Borrar' : 'Cancelar'),
    [Command.SetSetupKind]: (args) => ({ ...setup('Podcast'), kind: args.kind }),
    [Command.RenameSetup]: (args) => setup(String(args.to)),
    [Command.DeleteSetup]: () => null,
    [Command.SetGuestSettings]: (args) => ({ ...setup('Podcast'), guests: args.settings }),
  });
}

async function renderManager() {
  const onclose = vi.fn();
  await loadSetups();
  render(SetupsManager, { onclose });
  return onclose;
}

test('shows setups with active badge and detail', async () => {
  backend();
  await renderManager();
  const podcast = screen.getByRole('button', { name: /Podcast/ });
  expect(within(podcast).getByText('Activo')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Podcast' })).toBeInTheDocument();
  expect(screen.getByText('1 escenas · 0 fuentes')).toBeInTheDocument();
  expect(screen.getByText('Lienzo 1920×1080 · salida 1920×1080 a 60 fps')).toBeInTheDocument();
});

test('clicking a setup activates it', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: /Tutorial/ }));
  expect(calls.at(-1)).toEqual({ command: Command.ActivateSetup, args: { name: 'Tutorial' } });
  expect(screen.getByRole('heading', { name: 'Tutorial' })).toBeInTheDocument();
});

test('new setup requires a name and a kind before creating', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Nuevo setup' }));
  const name = screen.getByRole('textbox', { name: 'Nombre del setup' });
  const create = screen.getByRole('button', { name: 'Crear' });
  expect(name).toHaveFocus();
  expect(create).toBeDisabled();
  await userEvent.type(name, 'Podcast');
  expect(screen.getByText('Ya existe un setup con ese nombre')).toBeInTheDocument();
  await userEvent.clear(name);
  await userEvent.type(name, 'Charla');
  expect(create).toBeDisabled();
  const form = name.closest('form');
  if (!form) throw new Error('form');
  await userEvent.click(within(form).getByRole('radio', { name: 'Videollamada' }));
  expect(create).toBeEnabled();
  await userEvent.click(create);
  expect(argsOf(calls, Command.CreateSetup)[0]).toEqual({
    name: 'Charla',
    kind: 'call',
    firstScene: 'Escena',
  });
});

test('new setup form can be cancelled and import uses the header icon', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Nuevo setup' }));
  await userEvent.click(screen.getByRole('button', { name: 'Cancelar' }));
  expect(screen.queryByRole('textbox', { name: 'Nombre del setup' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Importar setup .rollive' }));
  expect(argsOf(calls, Command.ImportSetup)[0]).toEqual({
    file: '/tmp/in.rollive',
  });
});

test('duplicate, export and close from detail', async () => {
  const { calls } = backend();
  const onclose = await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Duplicar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Exportar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(argsOf(calls, Command.ExportSetup)[0]).toEqual({
    name: 'Podcast',
    file: '/tmp/out.rollive',
  });
  expect(calls.some((c) => c.command === Command.DuplicateSetup)).toBe(true);
  expect(onclose).toHaveBeenCalledOnce();
});

test('changes the kind of the active setup', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getAllByRole('radio', { name: 'Grabación' })[0] as HTMLElement);
  expect(argsOf(calls, Command.SetSetupKind)[0]).toEqual({ kind: 'record' });
});

test('remote guests are an option of stream and record setups', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('switch', { name: 'Invitados remotos' }));
  expect(argsOf(calls, Command.SetGuestSettings)[0]).toEqual({
    settings: guestSettings(true),
  });
  await userEvent.click(screen.getAllByRole('radio', { name: 'Videollamada' })[0] as HTMLElement);
  expect(screen.queryByRole('switch', { name: 'Invitados remotos' })).not.toBeInTheDocument();
});

test('renames inline', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Renombrar' }));
  const field = screen.getByRole('textbox', { name: 'Renombrar' });
  await userEvent.clear(field);
  await userEvent.type(field, 'Radio{Enter}');
  expect(argsOf(calls, Command.RenameSetup)[0]).toEqual({
    from: 'Podcast',
    to: 'Radio',
  });
});

test('delete asks first and respects cancel', async () => {
  const cancelled = backend(false);
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  expect(cancelled.calls.some((c) => c.command === Command.DeleteSetup)).toBe(false);
});

test('delete removes after confirmation', async () => {
  const { calls } = backend(true);
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  expect(argsOf(calls, Command.DeleteSetup)[0]).toEqual({ name: 'Podcast' });
});
