import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import SettingsTab from '$src/features/sources/properties/SettingsTab.svelte';
import { boxTransform } from '$src/features/transform/boxTransform';
import { select } from '$src/features/transform/selection.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { Scene } from '$src/shared/bindings/Scene';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { dataTransfer } from '$tests/support/dataTransfer';
import { sceneItem } from '$tests/support/sceneItem';

const canvas = { width: 1920, height: 1080 };

/** The camera source is shown by scene A (`s1`) and, through its own item, by scene B. */
function shared(): Setup {
  const current = richSetup();
  at(current.scenes.scenes, 1).items = [
    sceneItem('cam', boxTransform(50, 50, 640, 360), { id: 'cam-in-b' }),
  ];
  return current;
}

function mount(current: Setup, scene: Scene) {
  setups.active = current;
  const backend = fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [],
  });
  render(ContextMenu);
  const panel = render(SourcesPanel, { scene, collection: current.scenes, canvas, onadd: vi.fn() });
  const commands = () => sceneCommands(backend.calls);
  return { commands, panel };
}

beforeEach(() => select('s1', []));

test('a shared source edited from one scene changes the source both scenes show', async () => {
  const current = shared();
  const { commands } = mount(current, at(current.scenes.scenes, 1));
  render(SettingsTab, { source: at(current.scenes.sources, 0), scenes: [] });
  const name = screen.getByLabelText('Nombre');
  await userEvent.clear(name);
  await userEvent.type(name, 'Cámara cenital');
  await userEvent.click(screen.getByRole('button', { name: 'Guardar cambios' }));
  expect(commands()).toEqual([{ op: 'renameSource', source: 'cam', name: 'Cámara cenital' }]);
});

test('duplicating makes an independent copy instead of another reference', async () => {
  const current = shared();
  const { commands } = mount(current, at(current.scenes.scenes, 1));
  await fireEvent.contextMenu(screen.getByRole('button', { name: 'Cámara' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Duplicar' }));
  expect(commands()).toEqual([{ op: 'duplicate', scene: 's2', item: 'cam-in-b', into: 's2' }]);
});

test('removing a shared source takes it out of this scene only', async () => {
  const current = shared();
  const { commands } = mount(current, at(current.scenes.scenes, 1));
  await fireEvent.contextMenu(screen.getByRole('button', { name: 'Cámara' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Eliminar' }));
  expect(commands()).toEqual([{ op: 'removeItem', scene: 's2', item: 'cam-in-b' }]);
});

test('an item keeps its id when it moves, so later edits reach it', async () => {
  const current = shared();
  const scene = at(current.scenes.scenes, 0);
  const { commands, panel } = mount(current, scene);
  const transfer = dataTransfer();
  const rows = () => screen.getAllByRole('listitem');
  await fireEvent.dragStart(at(rows(), 1), { dataTransfer: transfer });
  await fireEvent.drop(at(rows(), 0), { dataTransfer: transfer });
  const reordered = { ...scene, items: [...scene.items].reverse() };
  await panel.rerender({ scene: reordered });
  const [camVisible] = screen.getAllByRole('button', { name: 'Mostrar u ocultar' });
  await userEvent.click(camVisible as HTMLElement);
  expect(commands()).toEqual([
    { op: 'moveItem', scene: 's1', item: 'cam-item', to: 1 },
    { op: 'setVisible', scene: 's1', item: 'cam-item', visible: false },
  ]);
});
