import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ScenesPanel from '$src/features/scenes/ScenesPanel.svelte';
import { sceneShortcut } from '$src/features/scenes/sceneShortcut';
import { studio } from '$src/features/studio/studioStore.svelte';
import { View } from '$src/features/studio/View';
import {
  closeSceneTransition,
  sceneTransitionDialog,
} from '$src/features/transition/sceneTransitionState.svelte';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { dataTransfer } from '$tests/support/dataTransfer';
import { richSetup } from '$tests/support/collection';

function backend() {
  const current = richSetup();
  return fakeBackend({ [Command.ApplySceneCommand]: () => current });
}

test('marks program and preview and shows shortcuts', () => {
  backend();
  studio.studioMode = true;
  render(ScenesPanel, { collection: richSetup().scenes });
  const rows = screen.getAllByRole('listitem');
  expect(at(rows, 0)).toHaveTextContent(/Conversación.*Programa/);
  expect(at(rows, 1)).toHaveTextContent(/Pantalla.*Previa/);
  expect(screen.getByText('⌘3')).toBeInTheDocument();
  expect(sceneShortcut(9)).toBeNull();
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
  const transfer = dataTransfer();
  await fireEvent.dragStart(at(items, 2), { dataTransfer: transfer });
  await fireEvent.dragOver(at(items, 0), { dataTransfer: transfer });
  await fireEvent.drop(at(items, 0), { dataTransfer: transfer });
  await fireEvent.drop(at(items, 2), { dataTransfer: transfer });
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
