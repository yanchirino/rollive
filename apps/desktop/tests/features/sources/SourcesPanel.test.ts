import { contextMenu } from '$src/shared/ui/contextMenuStore.svelte';
import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { dragRow } from '$tests/support/drag';
import { richSetup, verticalSetup } from '$tests/support/collection';

const canvas = { width: 1920, height: 1080 };

function renderPanel(sceneIndex = 0) {
  const current = richSetup();
  const backend = fakeBackend({ ['apply_scene_command']: () => current });
  const onadd = vi.fn();
  const scene = at(current.scenes.scenes, sceneIndex);
  render(SourcesPanel, { scene, collection: current.scenes, canvas, onadd });
  const commands = () => sceneCommands(backend.calls);
  return { onadd, commands };
}

test('lists topmost source first with visibility and lock state', () => {
  renderPanel();
  const rows = screen.getAllByRole('listitem');
  expect(rows[0]).toHaveTextContent('Micrófono');
  expect(rows[1]).toHaveTextContent('Cámara');
  const [visible] = screen.getAllByRole('button', { name: 'Mostrar u ocultar' });
  expect(visible).toHaveAttribute('aria-pressed', 'false');
});

test('toggles visibility and lock on the right item', async () => {
  const { commands } = renderPanel();
  const micVisible = at(screen.getAllByRole('button', { name: 'Mostrar u ocultar' }), 0);
  const camLock = at(screen.getAllByRole('button', { name: 'Bloquear o desbloquear' }), 1);
  await userEvent.click(micVisible);
  await userEvent.click(camLock);
  expect(commands()).toEqual([
    { op: 'setVisible', scene: 's1', item: 'mic-item', visible: true },
    { op: 'setLocked', scene: 's1', item: 'cam-item', locked: true },
  ]);
});

test('reorders rows into bottom-to-top indices and opens add', async () => {
  const { commands, onadd } = renderPanel();
  expect(screen.getByRole('region', { name: 'Fuentes · Conversación' })).toBeInTheDocument();
  const rows = screen.getAllByRole('listitem');
  dragRow(rows, 0, 1);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir fuente' }));
  expect(commands()).toEqual([{ op: 'moveItem', scene: 's1', item: 'mic-item', to: 0 }]);
  expect(onadd).toHaveBeenCalledOnce();
});

test('empty scene renders no rows', () => {
  renderPanel(1);
  expect(screen.queryAllByRole('listitem')).toHaveLength(0);
});

test('source menu opens properties and removes it only from this scene', async () => {
  const current = richSetup();
  const { calls } = fakeBackend({ ['apply_scene_command']: () => current });
  render(SourcesPanel, {
    scene: current.scenes.scenes[0] as never,
    collection: current.scenes,
    canvas,
    onadd: vi.fn(),
  });
  const choose = async (label: string) => {
    await fireEvent.contextMenu(screen.getByRole('button', { name: 'Micrófono' }));
    contextMenu.open?.items.find((item) => item.label === label)?.onselect?.();
  };
  await choose('Eliminar');
  await choose('Propiedades y filtros');
  const sent = sceneCommands(calls);
  expect(sent).toEqual([expect.objectContaining({ op: 'removeItem', scene: 's1' })]);
  expect(studio.view).toBe('sourceProperties');
});

test('source actions keep their order in the list and vertical canvas menus', async () => {
  const expected = [
    'Traer al frente',
    'Traer adelante',
    'Enviar atrás',
    'Enviar al fondo',
    'Propiedades y filtros',
    'Eliminar',
  ];
  renderPanel();
  await fireEvent.contextMenu(screen.getByRole('button', { name: 'Cámara' }));
  expect(contextMenu.open?.items.slice(-6).map((item) => item.label)).toEqual(expected);

  const current = verticalSetup(false);
  const scene = current.scenes.scenes.find((item) => item.id === 'v1');
  if (!scene) throw new Error('vertical scene');
  fakeBackend({ ['apply_scene_command']: () => current });
  render(SourcesPanel, {
    scene,
    collection: current.scenes,
    canvas: { width: 1080, height: 1920 },
    onadd: vi.fn(),
  });
  await fireEvent.contextMenu(
    screen.getAllByRole('button', { name: 'Cámara' }).at(-1) as HTMLElement,
  );
  expect(contextMenu.open?.items.slice(-6).map((item) => item.label)).toEqual(expected);
});

test('a second click on the only selected row deselects it', async () => {
  renderPanel();
  const [name] = screen.getAllByRole('button', { pressed: false }).filter((b) => b.title);
  await userEvent.click(name as HTMLElement);
  expect(name).toHaveAttribute('aria-pressed', 'true');
  await fireEvent.click(name as HTMLElement);
  expect(name).toHaveAttribute('aria-pressed', 'false');
});
