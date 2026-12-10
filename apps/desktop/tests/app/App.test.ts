import { studio } from '$src/features/studio/studioStore.svelte';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { appBackend } from '$tests/support/appBackend';
import { DEFAULT_PREFS } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

test('without active setup opens the setups manager', async () => {
  setups.active = null;
  appBackend(null);
  render(App);
  expect(await screen.findByRole('dialog', { name: 'Setups' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Abrir setups' }));
  expect(screen.getByRole('dialog', { name: 'Setups' })).toBeInTheDocument();
});

test('with active setup renders studio and handles undo shortcut', async () => {
  const current = richSetup();
  const { calls } = appBackend(current, {
    ['undo']: () => current,
    ['redo']: () => current,
  });
  render(App);
  await screen.findAllByText('3%');
  const [cpu, memory] = screen.getAllByRole('tooltip');
  expect(cpu).toHaveTextContent(/CPU.*Rollive.*3%.*Sistema.*40%/);
  expect(memory).toHaveTextContent(/Memoria.*0,1 GB.*0,5 GB.*Total del equipo.*1,0 GB/);
  await userEvent.keyboard('{Control>}z{/Control}');
  await userEvent.keyboard('{Control>}{Shift>}z{/Shift}{/Control}');
  await userEvent.keyboard('z');
  const history = calls.map((c) => c.command).filter((c) => c === 'undo' || c === 'redo');
  expect(history).toEqual(['undo', 'redo']);
});

test('sources panel opens the add source dialog for the edited scene', async () => {
  studio.studioMode = true;
  const current = richSetup();
  appBackend(current, {
    ['app_prefs']: () => ({ ...DEFAULT_PREFS, studioMode: true }),
  });
  render(App);
  await userEvent.click(await screen.findByRole('button', { name: 'Añadir fuente' }));
  expect(
    await screen.findByRole('dialog', { name: 'Añadir fuente a «Pantalla»' }),
  ).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Cancelar' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});
