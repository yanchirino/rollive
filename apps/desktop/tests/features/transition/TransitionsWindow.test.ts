import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { Command } from '$src/shared/ipc/Command';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { Setup } from '$src/shared/bindings/Setup';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import { defaultKind } from '$src/features/transition/defaultKind';
import { unreadableTransitions } from '$src/features/transition/unreadableTransitions.svelte';
import { richSetup } from '$tests/support/collection';
import TransitionsHarness from '$tests/features/transition/TransitionsHarness.svelte';
import { argsOf, type Call, sceneCommands } from '$tests/support/backend';
import { transitionBackend } from '$tests/features/transition/transitionBackend';
import { PluginCommand } from '$tests/support/PluginCommand';

function withTransition(kind: TransitionKind, name = ''): Setup {
  const setup = richSetup();
  setup.transitions.list.push({ id: 'extra', name, kind });
  setup.transitions.current = 'extra';
  setup.hotkeys.push({
    target: { type: 'quickTransition', quick: 'quick-cut' },
    bindings: ['CmdOrCtrl+1'],
  });
  return setup;
}

const list = () => within(screen.getByRole('list', { name: 'Transiciones' }));
const lastConfigured = (calls: readonly Call[]) =>
  argsOf(calls, Command.ConfigureTransition).at(-1)?.kind;

afterEach(() => {
  unreadableTransitions.ids = [];
});

test('adds a transition of a kind with a free name and shows its properties', async () => {
  const setup = richSetup();
  setup.transitions.list.push({ id: 'sw', name: 'Barrido', kind: defaultKind('swipe') });
  const { calls } = transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Barrido' }));
  expect(argsOf(calls, Command.AddTransition)).toEqual([
    { name: 'Barrido (2)', kind: defaultKind('swipe') },
  ]);
  expect(argsOf(calls, Command.SetCurrentTransition)).toEqual([{ id: 'new-1' }]);
  expect(await screen.findByRole('region', { name: 'Barrido (2)' })).toBeInTheDocument();
});

test('cut and fade cannot be removed; others go and select the last one', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('slide'), 'Lado'));
  render(TransitionsHarness, { onclose: () => {} });
  const remove = screen.getByRole('button', { name: 'Quitar transición' });
  expect(remove).toBeEnabled();
  await userEvent.click(list().getByRole('button', { name: 'Corte' }));
  expect(remove).toBeDisabled();
  expect(screen.getByText('Sin propiedades')).toBeInTheDocument();
  await userEvent.click(list().getByRole('button', { name: 'Lado' }));
  await userEvent.click(remove);
  expect(argsOf(calls, Command.RemoveTransition)).toEqual([{ id: 'extra' }]);
  await vi.waitFor(() => expect(screen.getByRole('region', { name: 'Fundido' })).toBeVisible());
});

test('the context menu renames, duplicates and removes', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('slide'), 'Lado'));
  render(TransitionsHarness, { onclose: () => {} });
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Lado' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Renombrar' }));
  const field = screen.getByLabelText('Renombrar');
  await userEvent.clear(field);
  await userEvent.type(field, 'Empuje{Enter}');
  expect(argsOf(calls, Command.RenameTransition)).toEqual([{ id: 'extra', name: 'Empuje' }]);
  await fireEvent.contextMenu(await list().findByRole('button', { name: 'Empuje' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Duplicar' }));
  expect(argsOf(calls, Command.AddTransition)).toEqual([
    { name: 'Empuje (2)', kind: defaultKind('slide') },
  ]);
  await fireEvent.contextMenu(await list().findByRole('button', { name: 'Empuje (2)' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Propiedades' }));
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Empuje (2)' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Quitar' }));
  expect(argsOf(calls, Command.RemoveTransition)).toEqual([{ id: 'new-1' }]);
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Corte' }));
  expect(screen.getByRole('menuitem', { name: 'Renombrar' })).toBeDisabled();
});

test('sets the duration of timed transitions', async () => {
  const { calls } = transitionBackend();
  render(TransitionsHarness, { onclose: () => {} });
  const duration = screen.getAllByLabelText('Duración')[0] as HTMLInputElement;
  await userEvent.clear(duration);
  await userEvent.type(duration, '900');
  duration.blur();
  expect(argsOf(calls, Command.SetTransitionDuration)).toEqual([{ ms: 900 }]);
});

test('swipe and slide edit direction and swipe in', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('swipe')));
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.selectOptions(screen.getByLabelText('Dirección'), 'Arriba');
  expect(lastConfigured(calls)).toEqual({ ...defaultKind('swipe'), direction: 'up' });
  await userEvent.click(screen.getByRole('switch', { name: 'Barrer hacia dentro' }));
  expect(lastConfigured(calls)).toEqual({
    ...defaultKind('swipe'),
    direction: 'up',
    swipeIn: true,
  });
});

test('slide edits its direction', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('slide')));
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.selectOptions(screen.getByLabelText('Dirección'), 'Derecha');
  expect(lastConfigured(calls)).toEqual({ type: 'slide', direction: 'right' });
});

test('fade to color edits colour and switch point', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('fadeToColor')));
  render(TransitionsHarness, { onclose: () => {} });
  const color = screen.getByLabelText('Color');
  await fireEvent.input(color, { target: { value: '#ff0000' } });
  await fireEvent.change(color);
  expect(lastConfigured(calls)).toEqual({ ...defaultKind('fadeToColor'), rgba: 0xff0000ff });
  const point = screen.getByLabelText('Punto de cambio');
  await userEvent.clear(point);
  await userEvent.type(point, '150');
  point.blur();
  expect(lastConfigured(calls)).toMatchObject({ switchPoint: 100 });
});

test('luma wipe edits image, softness and invert', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('lumaWipe')));
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.selectOptions(screen.getByLabelText('Imagen'), 'Reloj');
  expect(lastConfigured(calls)).toMatchObject({ image: 'clock' });
  const softness = screen.getByLabelText('Suavidad');
  await userEvent.clear(softness);
  await userEvent.type(softness, '0,5');
  softness.blur();
  expect(lastConfigured(calls)).toMatchObject({ softness: 0.5 });
  await vi.waitFor(() =>
    expect(setups.active?.transitions.list.at(-1)?.kind).toMatchObject({ softness: 0.5 }),
  );
  await tick();
  await userEvent.clear(softness);
  await userEvent.type(softness, '7');
  softness.blur();
  expect(lastConfigured(calls)).toMatchObject({ softness: 1 });
  await userEvent.click(screen.getByRole('switch', { name: 'Invertir' }));
  expect(lastConfigured(calls)).toMatchObject({ invert: true });
});

test('a stinger edits its file, point, decoding, matte and audio', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('stinger')), {
    [PluginCommand.DialogOpen]: () => '/clips/intro.webm',
  });
  render(TransitionsHarness, { onclose: () => {} });
  const browse = screen.getAllByRole('button', { name: 'Examinar' });
  await userEvent.click(browse[0] as HTMLElement);
  expect(lastConfigured(calls)).toMatchObject({ path: '/clips/intro.webm' });
  expect(await screen.findByText('intro.webm')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('radio', { name: 'Fotogramas' }));
  expect(lastConfigured(calls)).toMatchObject({ point: { unit: 'frame', value: 0 } });
  const value = screen.getByLabelText('Valor');
  await userEvent.clear(value);
  await userEvent.type(value, '45');
  value.blur();
  expect(lastConfigured(calls)).toMatchObject({ point: { unit: 'frame', value: 45 } });
  await userEvent.click(screen.getByRole('switch', { name: 'Decodificación por hardware' }));
  expect(lastConfigured(calls)).toMatchObject({ hwDecode: false });
  await userEvent.click(screen.getByRole('switch', { name: 'Precargar en memoria' }));
  expect(lastConfigured(calls)).toMatchObject({ preload: true });
  await userEvent.click(screen.getByRole('switch', { name: 'Matte de pista' }));
  expect(lastConfigured(calls)).toMatchObject({
    matte: { layout: 'horizontal', path: '', invert: false },
  });
  const layout = await screen.findByLabelText('Diseño del matte');
  await userEvent.selectOptions(layout, 'Archivo aparte');
  expect(lastConfigured(calls)).toMatchObject({ matte: { layout: 'separateFile' } });
  await userEvent.click(await screen.findByRole('switch', { name: 'Invertir matte' }));
  expect(lastConfigured(calls)).toMatchObject({ matte: { invert: true } });
  const matteBrowse = screen.getAllByRole('button', { name: 'Examinar' });
  await userEvent.click(matteBrowse[1] as HTMLElement);
  expect(lastConfigured(calls)).toMatchObject({ matte: { path: '/clips/intro.webm' } });
  await userEvent.selectOptions(
    screen.getByLabelText('Estilo de fundido de audio'),
    'Fundido cruzado',
  );
  expect(lastConfigured(calls)).toMatchObject({ audioFade: 'crossFade' });
  await userEvent.selectOptions(
    screen.getByLabelText('Monitorización de audio'),
    'Monitor y salida',
  );
  expect(lastConfigured(calls)).toMatchObject({ monitoring: 'monitorAndOutput' });
  await userEvent.click(screen.getByRole('switch', { name: 'Matte de pista' }));
  expect(lastConfigured(calls)).toMatchObject({ matte: null });
});

test('an unreadable stinger is marked in the list and its file field', async () => {
  transitionBackend(
    withTransition({ ...defaultKind('stinger'), path: '/gone.webm' } as TransitionKind),
  );
  unreadableTransitions.ids = ['extra'];
  render(TransitionsHarness, { onclose: () => {} });
  expect(screen.getAllByRole('img', { name: 'Archivo no encontrado' })).toHaveLength(2);
  expect(screen.getByText('Archivo no encontrado')).toBeInTheDocument();
});

test('a picked file dialog that is cancelled changes nothing', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('stinger')), {
    [PluginCommand.DialogOpen]: () => null,
  });
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.click(screen.getByRole('button', { name: 'Examinar' }));
  expect(argsOf(calls, Command.ConfigureTransition)).toEqual([]);
});

test('quick transitions show their hotkey and are edited, added and removed', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('slide'), 'Lado'));
  render(TransitionsHarness, { onclose: () => {} });
  const quick = within(screen.getByRole('list', { name: 'Transiciones rápidas' }));
  expect(quick.getByRole('button', { name: 'Corte ⌘1' })).toBeInTheDocument();
  await userEvent.click(quick.getByRole('button', { name: 'Fundido 300 ms' }));
  const editor = within(screen.getByRole('region', { name: 'Transición rápida' }));
  const duration = editor.getByLabelText('Duración');
  await userEvent.clear(duration);
  await userEvent.type(duration, '700');
  duration.blur();
  expect(argsOf(calls, Command.UpdateQuickTransition).at(-1)).toEqual({
    quick: { id: 'quick-fade', transition: 'fade', durationMs: 700, toBlack: false },
  });
  await userEvent.click(editor.getByRole('switch', { name: 'A negro' }));
  expect(argsOf(calls, Command.UpdateQuickTransition).at(-1)).toMatchObject({
    quick: { toBlack: true },
  });
  await userEvent.selectOptions(editor.getByLabelText('Transición'), 'Corte');
  expect(argsOf(calls, Command.UpdateQuickTransition).at(-1)).toMatchObject({
    quick: { transition: 'cut' },
  });
  await userEvent.click(editor.getByRole('button', { name: 'Quitar transición rápida' }));
  expect(argsOf(calls, Command.RemoveQuickTransition)).toEqual([{ id: 'quick-fade' }]);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición rápida' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Fundido a negro' }));
  expect(argsOf(calls, Command.AddQuickTransition)).toEqual([
    { transition: 'fade', durationMs: 300 },
  ]);
  expect(argsOf(calls, Command.UpdateQuickTransition).at(-1)).toMatchObject({
    quick: { transition: 'fade', toBlack: true },
  });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición rápida' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Lado' }));
  expect(argsOf(calls, Command.AddQuickTransition).at(-1)).toEqual({
    transition: 'extra',
    durationMs: 300,
  });
});

test('an empty quick list shows its placeholder', () => {
  const setup = richSetup();
  setup.transitions.quick = [];
  transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  expect(screen.getByText('Sin transiciones rápidas')).toBeInTheDocument();
});

test('each scene picks its own transition and duration', async () => {
  const setup = withTransition(defaultKind('stinger'), 'Logo');
  const { calls } = transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  const table = within(screen.getByRole('region', { name: 'Por escena' }));
  await userEvent.selectOptions(table.getByLabelText('Transición de Pantalla'), 'Fundido');
  expect(sceneCommands(calls).at(-1)).toEqual({
    op: 'setSceneTransition',
    scene: 's2',
    transition: { id: 'fade', durationMs: 300 },
  });
  const duration = await table.findByLabelText('Duración de Pantalla');
  await userEvent.clear(duration);
  await userEvent.type(duration, '1000');
  duration.blur();
  expect(sceneCommands(calls).at(-1)).toEqual({
    op: 'setSceneTransition',
    scene: 's2',
    transition: { id: 'fade', durationMs: 1000 },
  });
  await userEvent.selectOptions(table.getByLabelText('Transición de Pantalla'), 'Logo');
  expect(table.queryByLabelText('Duración de Pantalla')).not.toBeInTheDocument();
  await userEvent.selectOptions(table.getByLabelText('Transición de Pantalla'), 'Predeterminada');
  expect(sceneCommands(calls).at(-1)).toEqual({
    op: 'setSceneTransition',
    scene: 's2',
    transition: null,
  });
});

test('closes from its footer', async () => {
  transitionBackend();
  const onclose = vi.fn();
  render(TransitionsHarness, { onclose });
  await userEvent.click(screen.getByRole('button', { name: 'Cerrar' }));
  expect(onclose).toHaveBeenCalled();
});

test('move edits matched, appearing and disappearing paths and the switch point', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('move')));
  render(TransitionsHarness, { onclose: () => {} });
  const appearing = within(screen.getByRole('region', { name: 'Entrada' }));
  await userEvent.selectOptions(appearing.getByLabelText('Posición'), 'Arriba');
  expect(lastConfigured(calls)).toMatchObject({ appearing: { position: 'top' } });
  const matched = within(screen.getByRole('region', { name: 'Emparejados' }));
  await userEvent.selectOptions(matched.getByLabelText('Función'), 'Rebote');
  expect(lastConfigured(calls)).toMatchObject({
    matched: { easing: { kind: 'inOut', function: 'bounce' } },
  });
  const disappearing = within(screen.getByRole('region', { name: 'Salida' }));
  await userEvent.click(disappearing.getByRole('switch', { name: 'Fundido' }));
  expect(lastConfigured(calls)).toMatchObject({ disappearing: { fade: true } });
  const zoom = disappearing.getByRole('slider', { name: 'Zoom' });
  await fireEvent.change(zoom, { target: { value: '150' } });
  expect(lastConfigured(calls)).toMatchObject({ disappearing: { zoom: 150 } });
  const point = screen.getByRole('slider', { name: 'Punto de cambio' });
  await fireEvent.change(point, { target: { value: '70' } });
  expect(lastConfigured(calls)).toMatchObject({ switchPoint: 70 });
});
