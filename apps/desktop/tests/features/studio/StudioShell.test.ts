import { select, selection } from '$src/features/transform/selection.svelte';
import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import StudioShell from '$src/features/studio/StudioShell.svelte';
import { View } from '$src/features/studio/View';
import { editedSceneId } from '$src/features/studio/editedSceneId';
import { closeView, studio, toggleStudioMode } from '$src/features/studio/studioStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { StudioCanvas } from '$src/features/studio/StudioCanvas';
import { isCued } from '$src/features/transition/isCued';
import { canvasSize } from '$src/features/scenes/canvasSize';
import { richSetup, verticalSetup } from '$tests/support/collection';
import { guestChat } from '$src/features/guests/guestChatStore.svelte';

beforeEach(() => {
  studio.studioMode = true;
  studio.programBlack = false;
  closeView();
});

test('studio mode shows preview and program', async () => {
  const current = richSetup();
  setups.active = current;
  const { calls } = fakeBackend({ ['apply_scene_command']: () => current });
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  expect(screen.getByText('Vista previa')).toBeInTheDocument();
  expect(screen.getByText('Programa', { selector: 'strong' })).toBeInTheDocument();
  expect(screen.getByText('60 fps')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cambiar a vista básica' }));
  expect(studio.studioMode).toBe(false);
  await vi.waitFor(() =>
    expect(sceneCommands(calls)).toContainEqual({
      op: 'setProgram',
      scene: current.scenes.program,
    }),
  );
  expect(screen.queryByText('Vista previa')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cambiar a modo estudio' }));
  expect(studio.studioMode).toBe(true);
});

test('entering studio mode keeps the black program state', () => {
  studio.studioMode = false;
  studio.programBlack = true;
  fakeBackend({ ['set_studio_mode']: () => null });
  toggleStudioMode();
  expect(studio.programBlack).toBe(true);
});

test('rail items expose tooltips and switch view', async () => {
  const current = richSetup();
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  const rail = screen.getByRole('navigation', { name: 'Navegación' });
  for (const name of ['Studio', 'Grabaciones', 'Setups', 'Ajustes']) {
    expect(within(rail).getByRole('button', { name })).toBeInTheDocument();
  }
  expect(within(rail).getAllByRole('tooltip', { hidden: true })).toHaveLength(4);
  await userEvent.click(within(rail).getByRole('button', { name: 'Ajustes' }));
  expect(studio.view).toBe(View.Settings);
});

test('header setup button opens the setups manager', async () => {
  const current = richSetup();
  setups.active = current;
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: /Setup Podcast/ }));
  expect(studio.view).toBe(View.Setups);
});

test('edited scene follows preview only in studio mode', () => {
  const { scenes } = richSetup();
  expect(editedSceneId(scenes, true)).toBe('s2');
  expect(editedSceneId(scenes, false)).toBe('s1');
  expect(editedSceneId({ ...scenes, preview: null }, true)).toBe('s1');
});

test('each canvas has its own edited scene, size and cue', () => {
  const current = verticalSetup(false);
  const { scenes } = current;
  expect(editedSceneId(scenes, true, StudioCanvas.Vertical)).toBe('v2');
  expect(editedSceneId(scenes, false, StudioCanvas.Vertical)).toBe('v1');
  expect(editedSceneId(richSetup().scenes, false, StudioCanvas.Vertical)).toBe('s1');
  expect(canvasSize(current, 'v1')).toEqual({ width: 1080, height: 1920 });
  expect(canvasSize(current, 's1')).toEqual({ width: 1920, height: 1080 });
  expect(isCued({ ...scenes, preview: null })).toBe(true);
  expect(isCued({ ...richSetup().scenes, preview: 's1' })).toBe(false);
});

test('a vertical canvas adds its view, its scene list and the link', async () => {
  const current = verticalSetup();
  setups.active = current;
  const { calls } = fakeBackend({ ['apply_scene_command']: () => current });
  studio.studioMode = false;
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  expect(screen.getAllByRole('region', { name: 'Escenas' })).toHaveLength(2);
  expect(screen.getByText('Fuentes · Conversación').parentElement).toHaveTextContent('16:9');
  const vertical = within(screen.getByRole('region', { name: 'Vertical' }));
  expect(vertical.getByText('Programa · 9:16')).toBeInTheDocument();
  expect(screen.getByText('Programa · 16:9')).toBeInTheDocument();
  await userEvent.click(vertical.getByRole('toolbar', { name: 'Lienzo' }));
  expect(screen.getByText('Fuentes · Conversación').parentElement).toHaveTextContent('9:16');
  expect(vertical.queryByRole('button', { name: /enlazar escenas/i })).not.toBeInTheDocument();
  const link = within(screen.getAllByRole('region', { name: 'Escenas' })[1] as HTMLElement);
  expect(link.getByText('Une las escenas de la misma fila')).toHaveAttribute('role', 'tooltip');
  await userEvent.click(link.getByRole('button', { name: 'Desenlazar escenas' }));
  expect(sceneCommands(calls)).toEqual([{ op: 'linkVertical', linked: false }]);
  studio.canvas = StudioCanvas.Main;
});

test('studio mode shows the side panel as a card of the bottom row', async () => {
  const current = richSetup();
  setups.active = current;
  fakeBackend({ ['apply_scene_command']: () => current, ['set_studio_mode']: () => null });
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  const docks = () => screen.getByRole('region', { name: /^Fuentes/ }).parentElement;
  const panel = () => screen.getByRole('complementary');
  expect(docks()).toContainElement(panel());
  await userEvent.click(screen.getByRole('button', { name: 'Cambiar a vista básica' }));
  expect(docks()).not.toContainElement(panel());
});

test('side panel follows the setup kind', async () => {
  const stream = richSetup();
  guestChat.entries = [];
  const { calls } = fakeBackend({ ['send_guest_chat']: () => null });
  const first = render(StudioShell, { setup: stream, onaddsource: vi.fn() });
  const side = () => screen.getByRole('navigation', { name: 'Panel lateral' });
  expect(within(side()).getByText('Chat')).toBeInTheDocument();
  expect(within(side()).getByText('Destinos')).toBeInTheDocument();
  const recording = {
    ...stream,
    kind: 'record' as const,
    guests: { ...stream.guests, enabled: true },
  };
  await first.rerender({ setup: recording, onaddsource: vi.fn() });
  expect(within(side()).getByText('Chat')).toBeInTheDocument();
  expect(within(side()).queryByText('Destinos')).not.toBeInTheDocument();
  expect(within(side()).getByText('Invitados')).toBeInTheDocument();
  const box = screen.getByLabelText('Escribe un mensaje…');
  await userEvent.type(box, 'hola{Enter}');
  expect(calls.at(-1)).toEqual({ command: 'send_guest_chat', args: { text: 'hola' } });
  expect(screen.getByText('hola').closest('li')).toHaveClass('mine');

  await first.rerender({
    setup: { ...recording, guests: { ...recording.guests, enabled: false } },
    onaddsource: vi.fn(),
  });
  expect(screen.queryByRole('navigation', { name: 'Panel lateral' })).not.toBeInTheDocument();
  expect(screen.queryByRole('complementary')).not.toBeInTheDocument();
  await first.rerender({ setup: recording, onaddsource: vi.fn() });
  expect(screen.getByText('hola')).toBeInTheDocument();
  first.unmount();
  setups.active = { ...stream, kind: 'call' };
  render(StudioShell, { setup: setups.active, onaddsource: vi.fn() });
  expect(screen.queryByRole('navigation', { name: 'Panel lateral' })).not.toBeInTheDocument();
  expect(await screen.findByRole('button', { name: /Cámara virtual/ })).toBeDisabled();
});

test('header metrics open the stats window', async () => {
  const current = richSetup();
  setups.active = current;
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: 'Estadísticas' }));
  expect(studio.view).toBe(View.Stats);
});

test('pressing the background around the pictures deselects, a control does not', async () => {
  studio.studioMode = false;
  studio.canvas = StudioCanvas.Main;
  const current = richSetup();
  fakeBackend({ ['apply_scene_command']: () => current });
  render(StudioShell, { setup: current, onaddsource: () => undefined });
  select('s1', ['cam-item']);
  await fireEvent.pointerDown(screen.getByRole('button', { name: 'Multivista' }));
  expect(selection.items).toEqual(['cam-item']);
  await fireEvent.pointerDown(screen.getByText('Programa', { selector: 'strong' }));
  expect(selection.items).toEqual([]);
});

test.each([true, false])('transitions are a row below the mixer (studio mode %s)', (studioMode) => {
  studio.studioMode = studioMode;
  render(StudioShell, { setup: verticalSetup(), onaddsource: vi.fn() });
  const card = screen.getByRole('region', { name: 'Transiciones' });
  const mixer = screen.getByRole('region', { name: 'Mezclador' });
  expect(card.previousElementSibling).toBe(mixer);
  expect(card.parentElement?.children).toHaveLength(2);
  expect(within(card).getByRole('combobox', { name: 'Transición' })).toBeInTheDocument();
  expect(within(card).queryAllByRole('button', { name: 'Fundido a negro' })).toHaveLength(
    studioMode ? 1 : 0,
  );
});
