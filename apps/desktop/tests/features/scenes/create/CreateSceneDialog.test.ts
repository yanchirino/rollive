import { boxTransform } from '$src/features/transform/boxTransform';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import CreateSceneDialog from '$src/features/scenes/create/CreateSceneDialog.svelte';
import { placeSources } from '$src/features/scenes/create/placeSources';
import { sceneTemplates } from '$src/features/scenes/create/sceneTemplates';
import type { Setup } from '$src/shared/bindings/Setup';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { source } from '$tests/support/source';

const screenSource = source('scr', 'Pantalla', {
  type: 'display',
  displayId: '1',
  showCursor: true,
  hideRollive: true,
});

function withScreen(): Setup {
  const setup = richSetup();
  setup.scenes.sources.push(screenSource);
  return setup;
}

test('screen + camera puts the screen full and the camera in a corner', async () => {
  const current = withScreen();
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  const onclose = vi.fn();
  render(CreateSceneDialog, { setup: current, onclose });
  await userEvent.click(screen.getByRole('button', { name: /Pantalla \+ cámara/ }));
  expect(screen.getByText('3 seleccionadas')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('checkbox', { name: /Micrófono/ }));
  await userEvent.click(screen.getByRole('checkbox', { name: /Micrófono/ }));
  const name = screen.getByLabelText('Nombre de la escena');
  await userEvent.clear(name);
  expect(screen.getByRole('button', { name: 'Crear escena' })).toBeDisabled();
  await userEvent.type(name, 'Tutorial');
  await userEvent.click(screen.getByRole('button', { name: 'Crear escena' }));
  const command = sceneCommands(calls)[0];
  if (command?.op !== 'addScene') throw new Error('no scene added');
  expect(command.name).toBe('Tutorial');
  expect(command.items.map((i) => i.source)).toEqual(['mic', 'scr', 'cam']);
  expect(command.items[2]?.transform.x).toBeCloseTo(1382.4);
  expect(command.items[2]?.transform.width).toBe(480);
  expect(onclose).toHaveBeenCalled();
});

test('templates fall back to full size when no source fits a slot', () => {
  const two = sceneTemplates.find((t) => t.id === 'twoPeople')?.slots ?? [];
  const placed = placeSources(two, [screenSource], { width: 100, height: 100 });
  expect(placed).toEqual([
    {
      source: 'scr',
      transform: boxTransform(0, 0, 100, 100),
    },
  ]);
});
