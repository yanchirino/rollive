import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TransitionBar from '$src/features/transition/TransitionBar.svelte';
import { defaultKind } from '$src/features/transition/defaultKind';
import { unreadableTransitions } from '$src/features/transition/unreadableTransitions.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { View } from '$src/features/studio/View';
import type { Transitions } from '$src/shared/bindings/Transitions';
import { Command } from '$src/shared/ipc/Command';
import { richSetup } from '$tests/support/collection';
import { argsOf, sceneCommands } from '$tests/support/backend';
import { transitionBackend } from '$tests/features/transition/transitionBackend';

const base = (): Transitions => richSetup().transitions;

afterEach(() => {
  unreadableTransitions.ids = [];
  studio.view = View.Studio;
});

test('picks the current transition and its duration', async () => {
  const { calls } = transitionBackend();
  render(TransitionBar, { transitions: base(), collection: richSetup().scenes, studioMode: false });
  expect(screen.queryByRole('button', { name: /Transicionar/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('group', { name: 'Transiciones rápidas' })).not.toBeInTheDocument();
  const duration = screen.getByLabelText('Duración');
  await userEvent.clear(duration);
  await userEvent.type(duration, '500');
  duration.blur();
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'Corte');
  expect(argsOf(calls, Command.SetCurrentTransition)).toEqual([{ id: 'cut' }]);
  expect(argsOf(calls, Command.SetTransitionDuration)).toEqual([{ ms: 500 }]);
});

test('a stinger hides the duration and is marked when its file is missing', () => {
  transitionBackend();
  unreadableTransitions.ids = ['sting'];
  const transitions: Transitions = {
    ...base(),
    list: [...base().list, { id: 'sting', name: 'Logo', kind: defaultKind('stinger') }],
    current: 'sting',
  };
  render(TransitionBar, { transitions, collection: richSetup().scenes, studioMode: false });
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Archivo no encontrado' })).toBeInTheDocument();
});

test('opens the transitions window', async () => {
  transitionBackend();
  render(TransitionBar, { transitions: base(), collection: richSetup().scenes, studioMode: false });
  await userEvent.click(screen.getByRole('button', { name: 'Transiciones' }));
  expect(studio.view).toBe(View.Transitions);
});

test('studio mode runs quick transitions, fades to black and adds quick ones', async () => {
  const { calls } = transitionBackend();
  render(TransitionBar, { transitions: base(), collection: richSetup().scenes, studioMode: true });
  await userEvent.click(screen.getByRole('button', { name: 'Fundido 300 ms' }));
  await userEvent.click(screen.getByRole('button', { name: 'Corte' }));
  await userEvent.click(screen.getByRole('button', { name: 'Fundido a negro' }));
  expect(argsOf(calls, Command.RunQuickTransition)).toEqual([
    { id: 'quick-fade' },
    { id: 'quick-cut' },
    { id: 'quick-black' },
  ]);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición rápida' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Corte' }));
  expect(argsOf(calls, Command.AddQuickTransition)).toEqual([
    { transition: 'cut', durationMs: 300 },
  ]);
});

test('take sends the cued preview to program in studio mode', async () => {
  const { calls } = transitionBackend();
  const collection = { ...richSetup().scenes, preview: null };
  const { rerender } = render(TransitionBar, {
    transitions: { ...base(), current: 'cut', quick: [] },
    collection,
    studioMode: true,
  });
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Fundido a negro' })).not.toBeInTheDocument();
  const take = screen.getByRole('button', { name: /Transicionar/ });
  expect(take).toBeDisabled();
  await rerender({ collection: { ...collection, preview: 's2' } });
  await userEvent.click(take);
  expect(sceneCommands(calls).at(-1)).toEqual({ op: 'take', scene: 's2' });
});
