import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TransitionsPanel from '$src/features/transition/TransitionsPanel.svelte';
import { defaultKind } from '$src/features/transition/defaultKind';
import { unreadableTransitions } from '$src/features/transition/unreadableTransitions.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { View } from '$src/features/studio/View';
import type { Transitions } from '$src/shared/bindings/Transitions';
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
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: false,
  });
  expect(screen.queryByRole('button', { name: /^Transición$/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('group', { name: 'Transiciones rápidas' })).not.toBeInTheDocument();
  const duration = screen.getByLabelText('Duración');
  await userEvent.clear(duration);
  await userEvent.type(duration, '500');
  duration.blur();
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'Corte');
  expect(argsOf(calls, 'set_current_transition')).toEqual([{ id: 'cut' }]);
  expect(argsOf(calls, 'set_transition_duration')).toEqual([{ ms: 500 }]);
});

test('a stinger hides the duration and is marked when its file is missing', () => {
  transitionBackend();
  unreadableTransitions.ids = ['sting'];
  const transitions: Transitions = {
    ...base(),
    list: [...base().list, { id: 'sting', name: 'Logo', kind: defaultKind('stinger') }],
    current: 'sting',
  };
  render(TransitionsPanel, { transitions, collection: richSetup().scenes, studioMode: false });
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Archivo no encontrado' })).toBeInTheDocument();
});

test('opens the transitions window', async () => {
  transitionBackend();
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: false,
  });
  await userEvent.click(screen.getByRole('button', { name: 'Ajustes de transiciones' }));
  expect(studio.view).toBe(View.Transitions);
});

test('studio mode runs quick transitions, fades to black and adds quick ones', async () => {
  const { calls } = transitionBackend();
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: true,
  });
  await userEvent.click(screen.getByRole('button', { name: 'Fundido 300 ms' }));
  await userEvent.click(screen.getByRole('button', { name: 'Corte' }));
  for (const toBlack of screen.getAllByRole('button', { name: 'Fundido a negro' })) {
    await userEvent.click(toBlack);
  }
  expect(argsOf(calls, 'run_quick_transition')).toEqual([
    { id: 'quick-fade' },
    { id: 'quick-cut' },
    { id: 'quick-black' },
    { id: 'quick-black' },
  ]);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición rápida' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Corte' }));
  expect(argsOf(calls, 'add_quick_transition')).toEqual([{ transition: 'cut', durationMs: 300 }]);
});

test('take sends the cued preview to program in studio mode', async () => {
  const { calls } = transitionBackend();
  const collection = { ...richSetup().scenes, preview: null };
  const { rerender } = render(TransitionsPanel, {
    transitions: { ...base(), current: 'cut', quick: [] },
    collection,
    studioMode: true,
  });
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Fundido a negro' })).not.toBeInTheDocument();
  const take = screen.getByRole('button', { name: /^Transición$/ });
  expect(take).toBeDisabled();
  await rerender({ collection: { ...collection, preview: 's2' } });
  await userEvent.click(take);
  expect(sceneCommands(calls).at(-1)).toEqual({ op: 'take', scene: 's2' });
});
