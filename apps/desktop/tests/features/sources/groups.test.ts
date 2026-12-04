import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
import SourcesPanel from '$src/features/sources/SourcesPanel.svelte';
import { select, selection } from '$src/features/transform/selection.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { FULL_FRAME } from '$tests/support/fullFrame';

const canvas = { width: 1920, height: 1080 };

/** «Cámaras» groups the camera; «Vacío» is an empty group; the microphone stays loose. */
function grouped(): Setup {
  const current = richSetup();
  const group = (id: string, name: string, scene: string) =>
    source(id, name, { type: 'group', scene, width: 1920, height: 1080 });
  current.scenes.sources.push(group('grp', 'Cámaras', 'g1'), group('empty', 'Vacío', 'g2'));
  const main = at(current.scenes.scenes, 0);
  const transform = FULL_FRAME;
  current.scenes.scenes.push(
    { id: 'g1', name: 'Cámaras', kind: 'group', items: [at(main.items, 0)] },
    { id: 'g2', name: 'Vacío', kind: 'group', items: [] },
  );
  main.items = [sceneItem('grp', transform), sceneItem('empty', transform), at(main.items, 1)];
  return current;
}

function mount(current = grouped()) {
  setups.active = current;
  const backend = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(ContextMenu);
  render(SourcesPanel, {
    scene: at(current.scenes.scenes, 0),
    collection: current.scenes,
    canvas,
    onadd: vi.fn(),
  });
  return () => sceneCommands(backend.calls);
}

beforeEach(() => select('s1', []));

test('groups list their items indented and fold away', async () => {
  mount();
  const names = () => screen.getAllByRole('button', { name: /^(Cámaras|Cámara|Vacío|Micrófono)$/ });
  expect(names().map((b) => b.textContent?.trim())).toEqual([
    'Micrófono',
    'Vacío',
    'Cámaras',
    'Cámara',
  ]);
  expect(screen.getByText('Sin fuentes')).toBeInTheDocument();
  const [, fold] = screen.getAllByRole('button', { name: 'Plegar grupo' });
  await userEvent.click(fold as HTMLElement);
  expect(screen.queryByRole('button', { name: 'Cámara' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Desplegar grupo' }));
  expect(screen.getByRole('button', { name: 'Cámara' }).closest('.row')).toHaveClass('nested');
});

test('an item inside a group is edited in the group scene', async () => {
  const commands = mount();
  const child = screen.getByRole('button', { name: 'Cámara' }).closest('.row') as HTMLElement;
  await userEvent.click(within(child).getByRole('button', { name: 'Mostrar u ocultar' }));
  await userEvent.click(within(child).getByRole('button', { name: 'Cámara' }));
  expect(selection).toEqual({ scene: 'g1', items: ['cam-item'] });
  expect(commands()).toEqual([{ op: 'setVisible', scene: 'g1', item: 'cam-item', visible: false }]);
});

test('Ungroup is offered on a group and sends its item', async () => {
  const commands = mount();
  await fireEvent.contextMenu(screen.getByRole('button', { name: 'Cámaras' }));
  expect(screen.getByRole('menuitem', { name: 'Agrupar' })).toBeDisabled();
  await userEvent.click(screen.getByRole('menuitem', { name: 'Desagrupar' }));
  expect(commands()).toEqual([{ op: 'ungroup', scene: 's1', item: 'grp-item' }]);
});

test('Shift selects a run of rows and control toggles one', async () => {
  mount();
  await userEvent.click(screen.getByRole('button', { name: 'Micrófono' }));
  await fireEvent.click(screen.getByRole('button', { name: 'Cámaras' }), { shiftKey: true });
  expect(selection.items).toEqual(['mic-item', 'empty-item', 'grp-item']);
  await fireEvent.click(screen.getByRole('button', { name: 'Vacío' }), { ctrlKey: true });
  expect(selection.items).toEqual(['mic-item', 'grp-item']);
});
