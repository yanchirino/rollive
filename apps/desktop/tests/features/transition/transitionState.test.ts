import { AppEvent } from '$src/shared/bindings/AppEvent';
import { render, screen } from '@testing-library/svelte';
import TransitionsPanel from '$src/features/transition/TransitionsPanel.svelte';
import {
  transitionState,
  watchTransitionState,
} from '$src/features/transition/transitionState.svelte';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { emitEvent } from '$tests/support/emit';
import { richSetup } from '$tests/support/collection';

test('take is disabled while a transition runs', async () => {
  let handler = 0;
  fakeBackend({
    [PluginCommand.EventListen]: (args) => {
      handler = Number(args.handler);
      return 1;
    },
  });
  await watchTransitionState();
  const setup = richSetup();
  const [first, second] = setup.scenes.scenes;
  setup.scenes.preview = second?.id ?? null;
  render(TransitionsPanel, {
    transitions: setup.transitions,
    collection: setup.scenes,
    studioMode: true,
  });
  const take = screen.getByRole('button', { name: 'Transición' });
  expect(take).toBeEnabled();
  emitEvent(handler, AppEvent['transition-state'], true);
  expect(transitionState.running).toBe(true);
  await vi.waitFor(() => expect(take).toBeDisabled());
  emitEvent(handler, AppEvent['transition-state'], false);
  await vi.waitFor(() => expect(take).toBeEnabled());
  expect(first).toBeDefined();
});
