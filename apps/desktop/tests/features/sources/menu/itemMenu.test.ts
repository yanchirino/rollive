import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import { select, selection } from '$src/features/transform/selection.svelte';
import { boxTransform } from '$src/features/transform/boxTransform';
import { setups } from '$src/features/setups/setupStore.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { transformClipboard } from '$src/features/transform/transformClipboard.svelte';
import { sourceClipboard } from '$src/features/sources/clipboard/sourceClipboard.svelte';
import { itemTransitionDialog } from '$src/features/itemTransition/itemTransitionState.svelte';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';

const canvas = { width: 1920, height: 1080 };

/** Camera items `a` (bottom) and `b`, plus the muted microphone on top. */
function withTwoCameras(): Setup {
  const current = richSetup();
  const scene = at(current.scenes.scenes, 0);
  scene.items = [
    sceneItem('cam', boxTransform(100, 100, 200, 100), { id: 'a' }),
    sceneItem('cam', { ...boxTransform(1000, 600, 200, 100), rotation: 30 }, { id: 'b' }),
    ...scene.items.slice(1),
  ];
  return current;
}

function mount(current = withTwoCameras()) {
  setups.active = current;
  const backend = fakeBackend({
    [Command.ApplySceneCommand]: (args) => {
      const command = args.command as SceneCommand;
      if (command.op === 'addReference') {
        const scene = current.scenes.scenes.find((s) => s.id === command.scene);
        scene?.items.push(
          sceneItem(command.source, boxTransform(0, 0, 0, 0), { id: `ref-${scene.items.length}` }),
        );
      }
      return current;
    },
  });
  render(ContextMenu);
  render(SourcesPanel, {
    scene: at(current.scenes.scenes, 0),
    collection: current.scenes,
    canvas,
    onadd: vi.fn(),
  });
  const commands = () => sceneCommands(backend.calls);
  return { commands, current };
}

beforeEach(() => {
  select('s1', []);
  transformClipboard.copied = null;
  sourceClipboard.items = [];
});

const rows = () => screen.getAllByRole('button', { name: 'Cámara' });
const open = (row: number) => fireEvent.contextMenu(at(rows(), row));
const choose = async (...path: string[]) => {
  for (const name of path) await userEvent.click(screen.getByRole('menuitem', { name }));
};
const pick = async (name: string) =>
  userEvent.click(screen.getByRole('menuitemcheckbox', { name }));

test('Transform actions act on every selected item', async () => {
  const { commands } = mount();
  await userEvent.click(at(rows(), 0));
  await fireEvent.click(at(rows(), 1), { ctrlKey: true });
  expect(selection.items).toEqual(['b', 'a']);
  await open(0);
  await choose('Transformar', 'Girar 90° a la derecha');
  expect(commands().at(-1)).toMatchObject({
    op: 'setTransforms',
    items: [
      { item: 'a', transform: { rotation: 90 } },
      { item: 'b', transform: { rotation: 120 } },
    ],
  });
  for (const action of [
    'Girar 90° a la izquierda',
    'Girar 180°',
    'Voltear horizontal',
    'Voltear vertical',
    'Ajustar a la pantalla',
    'Estirar a la pantalla',
    'Centrar',
    'Centrar vertical',
    'Centrar horizontal',
    'Restablecer',
  ]) {
    await open(0);
    await choose('Transformar', action);
  }
  expect(commands().map((c) => c.op)).toEqual(Array(11).fill('setTransforms'));
  expect(commands().at(-1)).toMatchObject({
    items: [{ transform: { bounds: 'none', x: 0, rotation: 0 } }, { transform: { x: 0 } }],
  });
  await open(0);
  await choose('Transformar', 'Editar transformación…');
  expect(studio).toMatchObject({ view: 'sourceProperties', propertiesTab: 'transform' });
});

test('scale filter, blending and blending method submenus mark and set the choice', async () => {
  const { commands } = mount();
  await open(0);
  await choose('Filtro de escalado');
  expect(screen.getByRole('menuitemcheckbox', { name: 'Desactivado' })).toHaveAttribute(
    'aria-checked',
    'true',
  );
  await pick('Lanczos');
  await open(0);
  await choose('Modo de fusión');
  await pick('Multiplicar');
  await open(0);
  await choose('Método de fusión');
  await pick('Desactivar sRGB');
  expect(commands()).toEqual([
    { op: 'setScaleFilter', scene: 's1', item: 'b', filter: 'lanczos' },
    { op: 'setBlendMode', scene: 's1', item: 'b', mode: 'multiply' },
    { op: 'setBlendMethod', scene: 's1', item: 'b', method: 'srgbOff' },
  ]);
});

test('deinterlacing is offered for video devices only and sets mode and field order', async () => {
  const { commands } = mount();
  await open(0);
  await choose('Desentrelazado');
  expect(screen.getByText('Orden de campos')).toBeInTheDocument();
  await pick('Yadif 2x');
  await open(0);
  await choose('Desentrelazado');
  await pick('Inferior primero');
  expect(commands()).toEqual([
    { op: 'setDeinterlace', source: 'cam', deinterlace: { mode: 'yadif2x', fieldOrder: 'top' } },
    { op: 'setDeinterlace', source: 'cam', deinterlace: { mode: 'disable', fieldOrder: 'bottom' } },
  ]);
  await fireEvent.contextMenu(screen.getByRole('button', { name: 'Micrófono' }));
  expect(screen.queryByRole('menuitem', { name: 'Desentrelazado' })).not.toBeInTheDocument();
});

test('show and hide transitions open the item transition dialog', async () => {
  mount();
  await open(0);
  await choose('Transición al mostrar…');
  expect(itemTransitionDialog.open).toEqual({ scene: 's1', item: 'b', phase: 'show' });
  await open(1);
  await choose('Transición al ocultar…');
  expect(itemTransitionDialog.open).toEqual({ scene: 's1', item: 'a', phase: 'hide' });
  itemTransitionDialog.open = null;
});

test('grouping takes the selection; ungrouping only applies to groups', async () => {
  const { commands } = mount();
  select('s1', ['a', 'b']);
  await open(0);
  expect(screen.getByRole('menuitem', { name: 'Desagrupar' })).toBeDisabled();
  await choose('Agrupar');
  expect(commands()).toEqual([
    { op: 'groupItems', scene: 's1', items: ['a', 'b'], name: 'Grupo 1', sizes: [] },
  ]);
});

test('duplicate makes an independent copy in the same scene', async () => {
  const { commands } = mount();
  await open(1);
  await choose('Duplicar');
  expect(commands()).toEqual([{ op: 'duplicate', scene: 's1', item: 'a', into: 's1' }]);
});

test('paste reference places the same source where the copy was; paste duplicate copies it', async () => {
  const { commands } = mount();
  await open(0);
  expect(screen.getByRole('menuitem', { name: 'Pegar referencia' })).toBeDisabled();
  await choose('Copiar');
  await open(0);
  await choose('Pegar referencia');
  expect(commands()).toEqual([
    { op: 'addReference', scene: 's1', source: 'cam' },
    {
      op: 'setTransform',
      scene: 's1',
      item: 'ref-3',
      transform: expect.objectContaining({ x: 1000, rotation: 30 }),
    },
  ]);
  await open(0);
  await choose('Pegar duplicado');
  expect(commands().at(-1)).toEqual({ op: 'duplicate', scene: 's1', item: 'b', into: 's1' });
});

test('a pasted transform replaces the selected items transform and crop', async () => {
  const { commands } = mount();
  await open(0);
  expect(screen.getByRole('menuitem', { name: 'Pegar transformación' })).toBeDisabled();
  await choose('Copiar transformación');
  await open(1);
  await choose('Pegar transformación');
  expect(commands()).toEqual([
    {
      op: 'setTransform',
      scene: 's1',
      item: 'a',
      transform: expect.objectContaining({ x: 1000, y: 600, rotation: 30 }),
    },
  ]);
});
