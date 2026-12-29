import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TransitionsPanel from '$src/features/transition/TransitionsPanel.svelte';
import { unreadableTransitions } from '$src/features/transition/unreadableTransitions.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import { View } from '$src/features/studio/View';
import { transitionState } from '$src/features/transition/transitionState.svelte';
import { setLocale } from '$src/shared/i18n/translator.svelte';
import type { Transitions } from '$src/shared/bindings/Transitions';
import { richSetup } from '$tests/support/collection';
import { argsOf, sceneCommands } from '$tests/support/backend';
import { transitionBackend } from '$tests/features/transition/transitionBackend';

const base = (): Transitions => richSetup().transitions;

afterEach(() => {
  unreadableTransitions.ids = [];
  studio.view = View.Studio;
  studio.programBlack = false;
  transitionState.running = false;
  setLocale('es');
});

test('non-studio mode keeps only the selector and duration', async () => {
  const { calls } = transitionBackend();
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: false,
  });
  expect(screen.queryByRole('button', { name: 'Transición' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Fundido a negro' })).not.toBeInTheDocument();
  expect(screen.getByLabelText('Duración')).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'Mover');
  expect(argsOf(calls, 'set_current_transition')).toEqual([{ id: 'move' }]);
});

test('duration is hidden for an instant cut', () => {
  transitionBackend();
  const transitions: Transitions = {
    ...base(),
    list: [...base().list, { id: 'cut', name: '', kind: { type: 'cut' } }],
    current: 'cut',
  };
  render(TransitionsPanel, {
    transitions,
    collection: richSetup().scenes,
    studioMode: false,
  });
  expect(screen.queryByLabelText('Duración')).not.toBeInTheDocument();
});

test('manage transitions is the final separated selector option', async () => {
  transitionBackend();
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: false,
  });
  const select = screen.getByLabelText('Transición') as HTMLSelectElement;
  const options = [...select.options];
  expect(options.slice(-2, -1)[0]?.disabled).toBe(true);
  expect(options.at(-1)?.textContent).toBe('Administrar transiciones…');
  await userEvent.selectOptions(select, '__manage_transitions__');
  expect(studio.view).toBe(View.Transitions);
});

test('studio bar has one fade action and a dominant take action', async () => {
  const { calls } = transitionBackend();
  const collection = richSetup().scenes;
  render(TransitionsPanel, { transitions: base(), collection, studioMode: true });
  const fade = screen.getByRole('button', { name: 'Fundido a negro' });
  const take = screen.getByRole('button', { name: 'Transición' });
  expect(screen.getAllByRole('button', { name: 'Fundido a negro' })).toHaveLength(1);
  expect(screen.queryByRole('button', { name: 'Fundido 300 ms' })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Corte' })).not.toBeInTheDocument();
  expect(take).toHaveClass('primary');
  expect(take).toBeEnabled();
  await userEvent.click(fade);
  expect(fade).toHaveAttribute('aria-pressed', 'true');
  await userEvent.click(fade);
  expect(fade).toHaveAttribute('aria-pressed', 'false');
  await userEvent.click(take);
  expect(sceneCommands(calls).at(-1)).toEqual({ op: 'take', scene: 's2' });
});

test('take explains why it is disabled and when a transition is running', async () => {
  transitionBackend();
  const collection = { ...richSetup().scenes, preview: null };
  render(TransitionsPanel, { transitions: base(), collection, studioMode: true });
  const take = screen.getByRole('button', { name: 'Transición' });
  expect(take).toBeDisabled();
  await userEvent.hover(take.parentElement as HTMLElement);
  expect(
    await screen.findByText('La vista previa y el programa ya muestran la misma escena.'),
  ).toBeVisible();
  transitionState.running = true;
  expect(take).toBeDisabled();
  await userEvent.hover(take.parentElement as HTMLElement);
  expect(
    await screen.findByText('Espera a que termine la transición actual antes de iniciar otra.'),
  ).toBeVisible();
});

test.each([
  ['es', 'Fundido a negro', 'Transición'],
  ['en', 'Fade to black', 'Transition'],
] as const)('studio controls are localized in %s', (language, fadeLabel, takeLabel) => {
  setLocale(language);
  transitionBackend();
  render(TransitionsPanel, {
    transitions: base(),
    collection: richSetup().scenes,
    studioMode: true,
  });
  expect(screen.getByRole('button', { name: fadeLabel })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: takeLabel })).toBeInTheDocument();
  expect(
    screen.getByRole('combobox', { name: language === 'es' ? 'Transición' : 'Transition' }),
  ).toBeInTheDocument();
});
