import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ItemTransitionDialog from '$src/features/itemTransition/ItemTransitionDialog.svelte';
import {
  itemTransitionDialog,
  openItemTransition,
} from '$src/features/itemTransition/itemTransitionState.svelte';
import { TransitionPhase } from '$src/features/itemTransition/TransitionPhase';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

function mount(current: Setup, phase: TransitionPhase) {
  const backend = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  openItemTransition('s1', 'cam-item', phase);
  render(ItemTransitionDialog, { setup: current });
  return () => sceneCommands(backend.calls);
}

test('a show transition starts at the scene transition duration', async () => {
  const commands = mount(richSetup(), TransitionPhase.Show);
  expect(screen.getByRole('dialog', { name: 'Transición al mostrar · Cámara' })).toBeVisible();
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'fade');
  expect(screen.getByLabelText('Duración')).toHaveValue(300);
  await userEvent.clear(screen.getByLabelText('Duración'));
  await userEvent.type(screen.getByLabelText('Duración'), '500');
  await userEvent.click(screen.getByRole('button', { name: 'Aceptar' }));
  expect(commands()).toEqual([
    {
      op: 'setShowTransition',
      scene: 's1',
      item: 'cam-item',
      transition: { kind: { type: 'fade' }, durationMs: 500 },
    },
  ]);
  expect(itemTransitionDialog.open).toBeNull();
});

test('a hide transition can be removed, and cancelling sends nothing', async () => {
  const current = richSetup();
  at(at(current.scenes.scenes, 0).items, 0).hideTransition = {
    kind: { type: 'cut' },
    durationMs: 0,
  };
  const commands = mount(current, TransitionPhase.Hide);
  expect(screen.getByLabelText('Transición')).toHaveValue('cut');
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'none');
  await userEvent.click(screen.getByRole('button', { name: 'Aceptar' }));
  expect(commands()).toEqual([
    { op: 'setHideTransition', scene: 's1', item: 'cam-item', transition: null },
  ]);
  openItemTransition('s1', 'cam-item', TransitionPhase.Hide);
  await userEvent.click(await screen.findByRole('button', { name: 'Cancelar' }));
  expect(itemTransitionDialog.open).toBeNull();
  expect(commands()).toHaveLength(1);
});
