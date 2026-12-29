import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SceneTransitionDialog from '$src/features/transition/SceneTransitionDialog.svelte';
import {
  openSceneTransition,
  sceneTransitionDialog,
} from '$src/features/transition/sceneTransitionState.svelte';
import { richSetup } from '$tests/support/collection';
import { sceneCommands } from '$tests/support/backend';
import { transitionBackend } from '$tests/features/transition/transitionBackend';

test('edits the transition of one scene and closes', async () => {
  const setup = richSetup();
  setup.transitions.list.push({ id: 'cut', name: '', kind: { type: 'cut' } });
  const pause = setup.scenes.scenes[2];
  if (pause) pause.transition = { id: 'fade', durationMs: 1000 };
  const { calls } = transitionBackend(setup);
  openSceneTransition('s3');
  render(SceneTransitionDialog, { setup });
  expect(screen.getByRole('dialog', { name: 'Escena · Pausa' })).toBeInTheDocument();
  expect(screen.getByLabelText('Duración de Pausa')).toHaveValue(1000);
  await userEvent.selectOptions(screen.getByLabelText('Transición de Pausa'), 'Corte');
  expect(sceneCommands(calls)).toEqual([
    {
      op: 'setSceneTransition',
      scene: 's3',
      transition: { id: 'cut', durationMs: 1000 },
    },
  ]);
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(sceneTransitionDialog.scene).toBeNull();
});
