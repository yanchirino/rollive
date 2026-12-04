import { waitFor } from '@testing-library/svelte';
import { watchProjectorClicks } from '$src/features/projector/watchProjectorClicks';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';

test('clicks and double clicks on a projector go to the backend with their position', async () => {
  const { calls } = fakeBackend({ [Command.ProjectorClick]: () => null });
  const target = new EventTarget() as Window;
  watchProjectorClicks(target);
  target.dispatchEvent(new MouseEvent('click', { clientX: 10, clientY: 20 }));
  target.dispatchEvent(new MouseEvent('dblclick', { clientX: 30, clientY: 40 }));
  await waitFor(() => expect(calls).toHaveLength(2));
  expect(calls.map((c) => c.args)).toEqual([
    { x: 10, y: 20, double: false },
    { x: 30, y: 40, double: true },
  ]);
});
