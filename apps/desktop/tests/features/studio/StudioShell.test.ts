import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import StudioShell from '$src/features/studio/StudioShell.svelte';
import { View } from '$src/features/studio/View';
import { editedSceneId } from '$src/features/studio/editedSceneId';
import { closeView, studio } from '$src/features/studio/studioStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

beforeEach(() => {
  studio.studioMode = true;
  closeView();
});

test('studio mode shows preview and program', async () => {
  const current = richSetup();
  setups.active = current;
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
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

test('side panel follows the setup kind', async () => {
  const stream = richSetup();
  const { calls } = fakeBackend({ [Command.SendGuestChat]: () => null });
  const first = render(StudioShell, { setup: stream, onaddsource: vi.fn() });
  const side = () => screen.getByRole('navigation', { name: 'Panel lateral' });
  expect(within(side()).getByText('Chat')).toBeInTheDocument();
  expect(within(side()).getByText('Destinos')).toBeInTheDocument();
  first.unmount();
  const second = render(StudioShell, {
    setup: { ...stream, kind: 'record' },
    onaddsource: vi.fn(),
  });
  expect(within(side()).queryByText('Destinos')).not.toBeInTheDocument();
  const box = screen.getByLabelText('Escribe un mensaje…');
  await userEvent.type(box, 'hola{Enter}');
  expect(calls.at(-1)).toEqual({ command: Command.SendGuestChat, args: { text: 'hola' } });
  expect(screen.getByText('hola').closest('li')).toHaveClass('mine');
  second.unmount();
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
