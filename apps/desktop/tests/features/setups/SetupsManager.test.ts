import { tick } from 'svelte';
import { streaming } from '$src/features/streaming/streamingStore.svelte';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import { verticalSetup } from '$tests/support/collection';
import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SetupsManager from '$src/features/setups/SetupsManager.svelte';
import { loadSetups, setups } from '$src/features/setups/setupStore.svelte';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { dragRow } from '$tests/support/drag';
import { guestSettings, setup, summary } from '$tests/support/fixtures';

function backend(confirmDelete = true) {
  let names = ['Podcast', 'Tutorial'];
  return fakeBackend({
    active_setup: () => setup('Podcast'),
    list_setups: () => names.map((name) => summary(name)),
    activate_setup: (args) => setup(String(args.name)),
    create_setup: (args) => setup(String(args.name)),
    duplicate_setup: () => setup('Podcast copia'),
    import_setup: () => setup('Importado'),
    export_setup: () => null,
    [PluginCommand.DialogOpen]: () => '/tmp/in.rollive',
    [PluginCommand.DialogSave]: () => '/tmp/out.rollive',
    [PluginCommand.DialogMessage]: () => (confirmDelete ? 'Borrar' : 'Cancelar'),
    set_setup_kind: (args) => ({ ...setup('Podcast'), kind: args.kind }),
    rename_setup: (args) => {
      names = names.map((name) => (name === args.from ? String(args.to) : name));
      return setup(String(args.to));
    },
    delete_setup: () => null,
    ['order_setups']: (args) => (args.names as string[]).map((name) => summary(name)),
    apply_scene_command: (args) =>
      (args.command as SceneCommand).op === 'createVertical' ? verticalSetup() : setup('Podcast'),
    ['set_guest_settings']: (args) => ({ ...setup('Podcast'), guests: args.settings }),
  });
}

async function editName() {
  await userEvent.click(screen.getByRole('button', { name: 'Renombrar' }));
  const field = screen.getByRole('textbox', { name: 'Nombre del setup' });
  await userEvent.clear(field);
  return field;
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
  expect(screen.getByText('0 destinos · 6000 kbps')).toBeInTheDocument();
  expect(screen.getByText('Desactivados')).toBeInTheDocument();
  expect(screen.getByText('Lienzo 1920×1080 · salida 1920×1080 a 60 fps')).toBeInTheDocument();
});

test('clicking a setup activates it', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: /Tutorial/ }));
  expect(calls.at(-1)).toEqual({ command: 'activate_setup', args: { name: 'Tutorial' } });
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
  expect(argsOf(calls, 'create_setup')[0]).toEqual({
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
  expect(argsOf(calls, 'import_setup')[0]).toEqual({
    file: '/tmp/in.rollive',
  });
});

test('duplicate, export and close from detail', async () => {
  const { calls } = backend();
  const onclose = await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Duplicar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Exportar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(argsOf(calls, 'export_setup')[0]).toEqual({
    name: 'Podcast',
    file: '/tmp/out.rollive',
  });
  expect(calls.some((c) => c.command === 'duplicate_setup')).toBe(true);
  expect(onclose).toHaveBeenCalledOnce();
});

test('changes the kind of the active setup', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getAllByRole('radio', { name: 'Grabación' })[0] as HTMLElement);
  expect(argsOf(calls, 'set_setup_kind')[0]).toEqual({ kind: 'record' });
});

test('remote guests are an option of stream and record setups', async () => {
  const { calls } = backend();
  await renderManager();
  await userEvent.click(screen.getByRole('switch', { name: 'Invitados remotos' }));
  expect(argsOf(calls, 'set_guest_settings')[0]).toEqual({
    settings: guestSettings(true),
  });
  expect(screen.getByText('Hasta 6 invitados')).toBeInTheDocument();
  expect(screen.getAllByRole('radio', { name: /Emisión|Grabación|Videollamada/ })).toHaveLength(3);
  await userEvent.click(screen.getAllByRole('radio', { name: 'Videollamada' })[0] as HTMLElement);
  expect(screen.queryByRole('switch', { name: 'Invitados remotos' })).not.toBeInTheDocument();
});

test('the vertical format is switched on for the size of the main canvas', async () => {
  const { calls } = backend();
  await renderManager();
  const toggle = screen.getByRole('switch', { name: 'Formato vertical' });
  expect(screen.getByText('1080×1920')).toBeInTheDocument();
  await userEvent.click(toggle);
  await userEvent.click(toggle);
  expect(sceneCommands(calls)).toEqual([
    { op: 'createVertical', width: 1920, height: 1080, sizes: [] },
    { op: 'removeVertical' },
  ]);
});

test('the vertical format can be neither added nor removed while live', async () => {
  backend();
  await renderManager();
  const toggle = screen.getByRole('switch', { name: 'Formato vertical' });
  streaming.active = true;
  await tick();
  expect(toggle).not.toBeChecked();
  expect(toggle).toBeDisabled();
  setups.active = verticalSetup();
  await tick();
  expect(toggle).toBeChecked();
  expect(toggle).toBeDisabled();
  streaming.active = false;
  await tick();
  expect(toggle).toBeEnabled();
});

test('renames inline', async () => {
  const { calls } = backend();
  await renderManager();
  const field = await editName();
  await userEvent.type(field, 'Radio{Enter}');
  expect(argsOf(calls, 'rename_setup')).toEqual([{ from: 'Podcast', to: 'Radio' }]);
  expect(screen.getByRole('button', { name: 'Renombrar' })).toBeInTheDocument();
});

test('the pencil becomes a save button while the name is edited', async () => {
  const { calls } = backend();
  await renderManager();
  const field = await editName();
  expect(field).toHaveFocus();
  expect(screen.queryByRole('button', { name: 'Renombrar' })).not.toBeInTheDocument();
  const save = screen.getByRole('button', { name: 'Guardar' });
  expect(save).toBeDisabled();
  await userEvent.type(field, 'Tutorial{Enter}');
  expect(save).toBeDisabled();
  expect(argsOf(calls, 'rename_setup')).toEqual([]);
  await userEvent.clear(field);
  await userEvent.type(field, ' Radio ');
  await userEvent.click(save);
  expect(argsOf(calls, 'rename_setup')).toEqual([{ from: 'Podcast', to: 'Radio' }]);
  expect(setups.active?.name).toBe('Radio');
  expect(screen.getByRole('button', { name: /^Radio/ })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Guardar' })).not.toBeInTheDocument();
});

test('Escape or another setup leaves the name as it was', async () => {
  const { calls } = backend();
  const onclose = await renderManager();
  await userEvent.type(await editName(), 'Radio{Escape}');
  expect(screen.getByRole('heading', { name: 'Podcast' })).toBeInTheDocument();
  expect(onclose).not.toHaveBeenCalled();
  await editName();
  await userEvent.click(screen.getByRole('button', { name: /Tutorial/ }));
  expect(screen.getByRole('heading', { name: 'Tutorial' })).toBeInTheDocument();
  expect(argsOf(calls, 'rename_setup')).toEqual([]);
});

test('dragging a setup saves the new order', async () => {
  const { calls } = backend();
  await renderManager();
  const cards = () => screen.getAllByRole('button', { name: /escenas/ });
  dragRow(
    cards().map((card) => card.parentElement as HTMLElement),
    0,
    1,
  );
  await vi.waitFor(() => expect(setups.list[0]?.name).toBe('Tutorial'));
  expect(argsOf(calls, 'order_setups')).toEqual([{ names: ['Tutorial', 'Podcast'] }]);
  expect(cards().map((card) => card.textContent)).toEqual([
    expect.stringContaining('Tutorial'),
    expect.stringContaining('Podcast'),
  ]);
});

test('delete asks first and respects cancel', async () => {
  const cancelled = backend(false);
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  expect(cancelled.calls.some((c) => c.command === 'delete_setup')).toBe(false);
});

test('delete removes after confirmation', async () => {
  const { calls } = backend(true);
  await renderManager();
  await userEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  expect(argsOf(calls, 'delete_setup')[0]).toEqual({ name: 'Podcast' });
});

test('while a destination streams 9:16, only setups with the vertical format can be opened', async () => {
  const { calls } = backend();
  await renderManager();
  const card = () => screen.getByRole('button', { name: /^Tutorial/ });
  const create = () => screen.getByRole('button', { name: 'Nuevo setup' });
  const live = (vertical: boolean) => {
    const link = { id: 'tw', vertical, state: 'live' as const, bytesSent: 0 };
    Object.assign(streaming, { active: true, links: [link] });
  };
  live(true);
  await vi.waitFor(() => expect(card()).toHaveAttribute('aria-disabled', 'true'));
  expect(create()).toBeDisabled();
  expect(screen.getAllByText('No tiene formato vertical y un destino emite en 9:16')).toHaveLength(
    2,
  );
  await userEvent.click(card());
  expect(argsOf(calls, 'activate_setup')).toEqual([]);

  setups.list = setups.list.map((s) => ({ ...s, vertical: s.name === 'Tutorial' }));
  await vi.waitFor(() => expect(card()).toHaveAttribute('aria-disabled', 'false'));
  setups.list = setups.list.map((s) => ({ ...s, vertical: false }));
  live(false);
  await vi.waitFor(() => expect(create()).toBeEnabled());
  await userEvent.click(card());
  expect(argsOf(calls, 'activate_setup')).toEqual([{ name: 'Tutorial' }]);
});
