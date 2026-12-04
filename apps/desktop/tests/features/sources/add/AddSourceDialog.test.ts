import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import AddSourceDialog from '$src/features/sources/add/AddSourceDialog.svelte';
import { devicesFor, windowOptions } from '$src/features/sources/add/devices';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { FULL_FRAME } from '$tests/support/fullFrame';

const displays = [{ id: '1', name: 'Pantalla 1', width: 1920, height: 1080 }];
const windows = [{ id: '7', title: 'Doc', app: 'Pages' }];

function setup() {
  const current = richSetup();
  const backend = fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [Command.ListDisplays]: () => displays,
    [Command.ListWindows]: () => windows,
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [{ id: '0', name: 'FaceTime' }],
    [Command.ListAudioInputs]: () => [{ id: 'm', name: 'Shure' }],
  });
  const onclose = vi.fn();
  const target = at(current.scenes.scenes, 0);
  render(AddSourceDialog, { props: { collection: current.scenes, target, onclose } });
  const commands = () => sceneCommands(backend.calls);
  return { commands, onclose };
}

test('creates a display source with an automatic name', async () => {
  const { commands, onclose } = setup();
  expect(await screen.findByRole('option', { name: 'Pantalla 1 · 1920×1080' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Añadir fuente' }));
  expect(commands()).toEqual([
    {
      op: 'addSource',
      scene: 's1',
      name: 'Captura de pantalla 1',
      kind: { type: 'display', displayId: '1', showCursor: true, hideRollive: true },
    },
  ]);
  expect(onclose).toHaveBeenCalledOnce();
});

test('filters by category and search, text needs content', async () => {
  const { commands } = setup();
  await userEvent.click(screen.getByRole('button', { name: /Texto y gráficos/ }));
  expect(screen.queryByRole('button', { name: /Captura de pantalla/ })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: /^TextoTítulo/ }));
  const submit = screen.getByRole('button', { name: 'Añadir fuente' });
  expect(submit).toBeDisabled();
  await userEvent.type(screen.getByRole('textbox', { name: 'Texto' }), 'Hola');
  await userEvent.click(submit);
  expect(commands()[0]).toMatchObject({
    op: 'addSource',
    kind: { type: 'text', input: { type: 'manual', text: 'Hola' } },
  });
  await userEvent.click(screen.getByRole('button', { name: /^Todas/ }));
  await userEvent.type(screen.getByRole('searchbox', { name: 'Buscar tipo de fuente…' }), 'naveg');
  expect(screen.getAllByRole('button', { name: /Navegador/ })).toHaveLength(1);
});

test('adds an existing source', async () => {
  const { commands } = setup();
  await userEvent.click(screen.getByRole('button', { name: /Dispositivo de vídeo/ }));
  await userEvent.click(screen.getByRole('radio', { name: 'Añadir existente (1)' }));
  await userEvent.click(screen.getByRole('button', { name: 'Añadir fuente' }));
  expect(commands()).toEqual([{ op: 'addReference', scene: 's1', source: 'cam' }]);
});

test('types without sources only offer a new one', async () => {
  setup();
  await userEvent.click(screen.getByRole('button', { name: /Color sólido/ }));
  expect(screen.queryByRole('radio', { name: /Añadir existente/ })).not.toBeInTheDocument();
});

test('a new colour starts grey at full HD and its size stays within limits', async () => {
  const { commands } = setup();
  await userEvent.click(screen.getByRole('button', { name: /Color sólido/ }));
  const width = screen.getByRole('spinbutton', { name: 'Ancho' });
  await userEvent.clear(width);
  await userEvent.type(width, '9999');
  const height = screen.getByRole('spinbutton', { name: 'Alto' });
  await userEvent.clear(height);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir fuente' }));
  expect(commands()[0]).toMatchObject({
    op: 'addSource',
    kind: { type: 'color', rgba: 0xd1d1d1ff, width: 4096, height: 1 },
  });
});

test('device lists per type', async () => {
  setup();
  expect(await windowOptions(false, false)).toEqual([{ value: '7', label: '[Pages] Doc' }]);
  expect(await devicesFor('appAudio')).toEqual([
    { value: 'com.apple.iWork.Pages', label: 'Pages' },
  ]);
  expect(await devicesFor('window')).toEqual([]);
  expect(await devicesFor('camera')).toEqual([{ value: '0', label: 'FaceTime' }]);
  expect(await devicesFor('audioInput')).toEqual([{ value: 'm', label: 'Shure' }]);
  expect(await devicesFor('color')).toEqual([]);
  expect(screen.getByRole('dialog', { name: 'Añadir fuente a «Conversación»' })).toBeVisible();
});

test('scenes that would end up inside themselves are never offered', async () => {
  const current = richSetup();
  const [a, b] = current.scenes.scenes;
  current.scenes.sources.push(source('show-b', 'Escena B', { type: 'scene', scene: 's2' }));
  a?.items.push(sceneItem('show-b', FULL_FRAME));
  fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(AddSourceDialog, {
    props: { collection: current.scenes, target: b as never, onclose: vi.fn() },
  });
  await userEvent.click(screen.getByRole('button', { name: /^Escena/ }));
  const options = screen.getAllByRole('option').map((o) => o.textContent);
  expect(options).toEqual(['Pausa']);
  expect(screen.queryByRole('radio', { name: /Añadir existente/ })).not.toBeInTheDocument();
});
