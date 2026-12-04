import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import AddSourceDialog from '$src/features/sources/add/AddSourceDialog.svelte';
import SourcePropertiesWindow from '$src/features/sources/properties/SourcePropertiesWindow.svelte';
import { installed } from '$src/features/extensions/extensionsStore.svelte';
import { configOfKind } from '$src/features/sources/properties/configOfKind';
import { typeOfKind } from '$src/features/sources/add/typeOfKind';
import { Command } from '$src/shared/ipc/Command';
import type { Setup } from '$src/shared/bindings/Setup';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { GRADIENT, INVERT } from '$tests/support/manifests';

beforeEach(() => {
  installed.list = [GRADIENT, INVERT];
});

afterEach(() => {
  installed.list = [];
});

function backend(current: Setup) {
  const { calls } = fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [],
  });
  return () => sceneCommands(calls);
}

test('extension sources appear in the add-source grid with their properties', async () => {
  const current = richSetup();
  const commands = backend(current);
  const target = at(current.scenes.scenes, 0);
  render(AddSourceDialog, { props: { collection: current.scenes, target, onclose: vi.fn() } });
  expect(screen.queryByRole('button', { name: /Invertir/ })).toBeNull();
  await userEvent.type(screen.getByLabelText('Buscar tipo de fuente…'), 'degr');
  await userEvent.click(screen.getByRole('button', { name: /Degradado/ }));
  expect(screen.getByLabelText('Nombre')).toHaveValue('Degradado 1');
  fireEvent.change(screen.getByRole('slider', { name: 'Velocidad' }), {
    target: { value: '1' },
  });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir fuente' }));
  expect(commands()).toEqual([
    {
      op: 'addSource',
      scene: target.id,
      name: 'Degradado 1',
      kind: {
        type: 'extension',
        extension: 'rollive.gradient',
        properties: { from: 0x2563ebff, speed: 1, vertical: 0, shape: 1 },
      },
    },
  ]);
});

test('extension sources edit back through the same form', () => {
  const kind = { type: 'extension' as const, extension: 'x', properties: { a: 1 } };
  expect(typeOfKind(kind)).toBe('extension');
  expect(configOfKind(kind).extension).toEqual({ extension: 'x', properties: { a: 1 } });
});

test('extension filters are offered, listed by name and edited generically', async () => {
  const current = richSetup();
  const cam = at(current.scenes.sources, 0);
  cam.filters = [
    {
      id: 'e1',
      enabled: true,
      kind: { type: 'extension', extension: 'rollive.invert', properties: {} },
    },
    {
      id: 'e2',
      enabled: true,
      kind: { type: 'extension', extension: 'rollive.gone', properties: {} },
    },
  ];
  const commands = backend(current);
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'cam-item',
    onclose: vi.fn(),
  });
  expect(screen.getByRole('button', { name: 'rollive.gone' })).toBeInTheDocument();
  fireEvent.change(screen.getByRole('slider', { name: 'Cantidad' }), {
    target: { value: '0.5' },
  });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir filtro' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Invertir' }));
  expect(commands()).toEqual([
    {
      op: 'updateFilter',
      source: 'cam',
      filter: {
        id: 'e1',
        enabled: true,
        kind: { type: 'extension', extension: 'rollive.invert', properties: { amount: 0.5 } },
      },
    },
    {
      op: 'addExtensionFilter',
      source: 'cam',
      config: { extension: 'rollive.invert', properties: { amount: 1 } },
    },
  ]);
});
