import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ScenesPanel from '$src/features/scenes/ScenesPanel.svelte';
import { sceneShortcut } from '$src/features/scenes/sceneShortcut';
import { studio } from '$src/features/studio/studioStore.svelte';
import { View } from '$src/features/studio/View';
import {
  closeSceneTransition,
  sceneTransitionDialog,
} from '$src/features/transition/sceneTransitionState.svelte';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { dragRow } from '$tests/support/drag';
import { StudioCanvas } from '$src/features/studio/StudioCanvas';
import { richSetup, verticalSetup } from '$tests/support/collection';

function backend() {
  const current = richSetup();
  return fakeBackend({ ['apply_scene_command']: () => current });
}

test('marks program and preview and shows shortcuts', () => {
  backend();
  studio.studioMode = true;
  render(ScenesPanel, { collection: richSetup().scenes });
  const rows = screen.getAllByRole('listitem');
  expect(at(rows, 0)).toHaveTextContent(/Conversación.*Programa/);
  expect(at(rows, 1)).toHaveTextContent(/Pantalla.*Previa/);
});

test('a shortcut belongs to its scene, wherever the scene is in the list', async () => {
  backend();
  studio.studioMode = false;
  const { scenes } = richSetup();
  const hotkeys: Hotkey[] = [
    { target: { type: 'scene', scene: 's3' }, bindings: ['CmdOrCtrl+Shift+3'] },
  ];
  expect(sceneShortcut(hotkeys, 's2')).toBeNull();
  const { rerender } = render(ScenesPanel, { collection: scenes, hotkeys });
  expect(at(screen.getAllByRole('listitem'), 2)).toHaveTextContent(/Pausa.*⌘⇧3/);
  await rerender({ collection: { ...scenes, scenes: [...scenes.scenes].reverse() } });
  expect(screen.getByText('⌘⇧3').closest('li')).toHaveTextContent('Pausa');
});

test('click cues preview in studio mode and program otherwise', async () => {
  const { calls } = backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  studio.studioMode = true;
  await userEvent.click(screen.getByRole('button', { name: 'Pausa' }));
  studio.studioMode = false;
  await userEvent.click(screen.getByRole('button', { name: 'Pausa' }));
  studio.studioMode = true;
  expect(sceneCommands(calls)).toEqual([
    { op: 'setPreview', scene: 's3' },
    { op: 'setProgram', scene: 's3' },
  ]);
});

test('add opens the new scene dialog and rows reorder by drag', async () => {
  const { calls } = backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir escena' }));
  expect(studio.view).toBe(View.CreateScene);
  const items = screen.getAllByRole('listitem');
  dragRow(items, 2, 0);
  expect(sceneCommands(calls)).toEqual([{ op: 'moveScene', from: 2, to: 0 }]);
});

test('scene menu renames and deletes', async () => {
  const { calls } = backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  const openMenu = async (row: number) =>
    userEvent.click(at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), row));
  await openMenu(2);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Renombrar' }));
  const field = screen.getByRole('textbox', { name: 'Renombrar' });
  expect(field).toHaveFocus();
  await userEvent.clear(field);
  await userEvent.type(field, 'Descanso{Enter}');
  await openMenu(2);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Borrar' }));
  expect(sceneCommands(calls)).toEqual([
    { op: 'renameScene', scene: 's3', name: 'Descanso' },
    { op: 'removeScene', scene: 's3' },
  ]);
});

test('Escape cancels scene rename without saving', async () => {
  const { calls } = backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), 0));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Renombrar' }));
  const field = screen.getByRole('textbox', { name: 'Renombrar' });
  await userEvent.type(field, ' temporal');
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('textbox', { name: 'Renombrar' })).not.toBeInTheDocument();
  expect(sceneCommands(calls)).toEqual([]);
});

test('menu closes on outside click and blank rename is ignored', async () => {
  const { calls } = backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), 0));
  expect(screen.getByRole('menu')).toBeInTheDocument();
  await userEvent.click(document.body);
  expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), 0));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Renombrar' }));
  await userEvent.clear(screen.getByRole('textbox', { name: 'Renombrar' }));
  await userEvent.keyboard('{Enter}');
  expect(sceneCommands(calls)).toEqual([]);
});

test('the scene menu opens its own transition', async () => {
  backend();
  render(ScenesPanel, { collection: richSetup().scenes });
  await userEvent.click(at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), 2));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Transición de la escena' }));
  expect(sceneTransitionDialog.scene).toBe('s3');
  closeSceneTransition();
});

test('both canvases offer the same scene menu, and linked rows share their transition', async () => {
  backend();
  const { scenes } = verticalSetup();
  const open = async (row: number) => {
    await userEvent.click(
      at(screen.getAllByRole('button', { name: 'Opciones de la escena' }), row),
    );
    return screen.getAllByRole('menuitem').map((item) => item.textContent?.trim());
  };
  const { unmount } = render(ScenesPanel, { collection: scenes });
  const main = await open(1);
  unmount();
  const view = render(ScenesPanel, { collection: scenes, canvas: StudioCanvas.Vertical });
  expect(await open(1)).toEqual(main);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Transición de la escena' }));
  expect(sceneTransitionDialog.scene).toBe('s2');
  await view.rerender({ collection: verticalSetup(false).scenes });
  await open(1);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Transición de la escena' }));
  expect(sceneTransitionDialog.scene).toBe('v2');
  closeSceneTransition();
});

test('the vertical list drives, adds and reorders its own scenes', async () => {
  const { calls } = backend();
  studio.studioMode = false;
  render(ScenesPanel, { collection: verticalSetup().scenes, canvas: StudioCanvas.Vertical });
  expect(screen.getByText('· 9:16')).toBeInTheDocument();
  expect(screen.queryByText(/⌘/)).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Pantalla' }));
  expect(studio.canvas).toBe(StudioCanvas.Vertical);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir escena' }));
  const items = screen.getAllByRole('listitem');
  dragRow(items, 1, 0);
  expect(sceneCommands(calls)).toEqual([
    { op: 'setProgram', scene: 'v2' },
    { op: 'addVerticalScene', name: 'Escena 3' },
    { op: 'moveScene', from: 4, to: 3 },
  ]);
  studio.canvas = StudioCanvas.Main;
});
