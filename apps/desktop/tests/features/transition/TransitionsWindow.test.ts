import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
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
import { setLocale } from '$src/shared/i18n/translator.svelte';
import { hotkeySections } from '$src/features/hotkeys/hotkeySections';
import { transitionState } from '$src/features/transition/transitionState.svelte';

function withTransition(kind: TransitionKind, name = ''): Setup {
  const setup = richSetup();
  if (kind.type !== 'cut') {
    setup.transitions.list.push({ id: 'cut', name: '', kind: { type: 'cut' } });
  }
  setup.transitions.list.push({ id: 'extra', name, kind });
  setup.transitions.current = 'extra';
  setup.hotkeys.push({
    target: { type: 'quickTransition', quick: 'quick-cut' },
    bindings: ['CmdOrCtrl+1'],
  });
  return setup;
}

const list = (label = 'Transiciones') => within(screen.getByRole('list', { name: label }));
const lastConfigured = (calls: readonly Call[]) =>
  argsOf(calls, 'configure_transition').at(-1)?.kind;

afterEach(() => {
  unreadableTransitions.ids = [];
  transitionState.running = false;
  setLocale('es');
});

test('adds a transition of a kind with a free name and shows its properties', async () => {
  const setup = richSetup();
  setup.transitions.list.push({ id: 'sw', name: 'Barrido', kind: defaultKind('swipe') });
  const { calls } = transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Barrido' }));
  expect(argsOf(calls, 'add_transition')).toEqual([
    { name: 'Barrido (2)', kind: defaultKind('swipe') },
  ]);
  expect(argsOf(calls, 'set_current_transition')).toEqual([{ id: 'new-1' }]);
  expect(await screen.findByRole('region', { name: 'Barrido (2)' })).toBeInTheDocument();
});

test('Cut remains available in the add menu', async () => {
  const { calls } = transitionBackend();
  render(TransitionsHarness, { onclose: () => {} });
  await userEvent.click(screen.getByRole('button', { name: 'Añadir transición' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Corte' }));
  expect(argsOf(calls, 'add_transition')).toEqual([{ name: 'Corte', kind: { type: 'cut' } }]);
  expect(argsOf(calls, 'set_current_transition')).toEqual([{ id: 'new-1' }]);
  expect(screen.getByRole('button', { name: 'Corte' })).toBeInTheDocument();
});

test.each([
  ['es', 'Mover y Fundido son transiciones predeterminadas.', 'Mover', 'Fundido', 'Corte'],
  ['en', 'Move and Fade are default transitions.', 'Move', 'Fade', 'Cut'],
] as const)(
  'default transitions stay and cut can be removed (%s)',
  async (language, hint, move, fade, cut) => {
    setLocale(language);
    const setup = richSetup();
    setup.transitions.list.push({ id: 'cut', name: '', kind: { type: 'cut' } });
    setup.transitions.current = 'cut';
    const { calls } = transitionBackend(setup);
    render(TransitionsHarness, { onclose: () => {} });
    const items = list(language === 'es' ? 'Transiciones' : 'Transitions');
    const remove = screen.getByRole('button', {
      name: language === 'es' ? 'Quitar transición' : 'Remove transition',
    });
    expect(remove).toBeEnabled();
    await userEvent.click(items.getByRole('button', { name: move }));
    expect(remove).toBeDisabled();
    await userEvent.hover(remove.parentElement as HTMLElement);
    expect(await screen.findByText(hint)).toBeVisible();
    expect(argsOf(calls, 'remove_transition')).toEqual([]);
    await userEvent.click(items.getByRole('button', { name: fade }));
    expect(remove).toBeDisabled();
    await userEvent.click(items.getByRole('button', { name: cut }));
    expect(remove).toBeEnabled();
    await userEvent.click(remove);
    expect(argsOf(calls, 'remove_transition')).toEqual([{ id: 'cut' }]);
    await vi.waitFor(() => expect(items.getByRole('button', { name: fade })).toBeVisible());
  },
);

test('context removal preserves a nonselected cut quick action and scene override', async () => {
  const setup = withTransition(defaultKind('slide'), 'Lado');
  setup.transitions.quick.push({
    id: 'quick-legacy-cut',
    transition: 'cut',
    durationMs: 300,
    toBlack: false,
  });
  setup.hotkeys.push({
    target: { type: 'quickTransition', quick: 'quick-legacy-cut' },
    bindings: ['CmdOrCtrl+2'],
  });
  const scene = setup.scenes.scenes[0];
  if (!scene) throw new Error('scene');
  scene.transition = { id: 'cut', durationMs: 600 };
  const { calls, state } = transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Corte' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Quitar' }));
  expect(argsOf(calls, 'remove_transition')).toEqual([{ id: 'cut' }]);
  expect(state.setup.transitions.current).toBe('extra');
  expect(state.setup.transitions.list.some((transition) => transition.id === 'cut')).toBe(false);
  expect(
    state.setup.transitions.quick.find((quick) => quick.id === 'quick-legacy-cut')?.transition,
  ).toBe('00000000-0000-0000-0000-000000000000');
  expect(state.setup.scenes.scenes[0]?.transition?.id).toBe('fade');
  expect(
    state.setup.hotkeys.some(
      (hotkey) =>
        hotkey.target.type === 'quickTransition' && hotkey.target.quick === 'quick-legacy-cut',
    ),
  ).toBe(true);
});

test('remove is disabled with a reason while a transition runs', async () => {
  transitionState.running = true;
  const { calls } = transitionBackend(withTransition(defaultKind('slide'), 'Lado'));
  render(TransitionsHarness, { onclose: () => {} });
  const remove = screen.getByRole('button', { name: 'Quitar transición' });
  expect(remove).toBeDisabled();
  await userEvent.hover(remove.parentElement as HTMLElement);
  expect(
    await screen.findByText('Espera a que termine la transición antes de quitarla.'),
  ).toBeVisible();
  await userEvent.click(remove);
  expect(argsOf(calls, 'remove_transition')).toEqual([]);
});

test('an existing extra move transition stays removable after migration', async () => {
  const setup = richSetup();
  const defaultMove = setup.transitions.list[0];
  if (!defaultMove) throw new Error('Missing default transition');
  setup.transitions.list.push({
    id: 'old-move',
    name: 'Movimiento guardado',
    kind: { ...defaultMove.kind },
  });
  setup.transitions.current = 'old-move';
  const { calls } = transitionBackend(setup);
  render(TransitionsHarness, { onclose: () => {} });
  const remove = screen.getByRole('button', { name: 'Quitar transición' });
  expect(remove).toBeEnabled();
  await userEvent.click(remove);
  expect(argsOf(calls, 'remove_transition')).toEqual([{ id: 'old-move' }]);
});

test('the context menu renames, duplicates and removes', async () => {
  const { calls } = transitionBackend(withTransition(defaultKind('slide'), 'Lado'));
  render(TransitionsHarness, { onclose: () => {} });
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Lado' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Renombrar' }));
  const field = screen.getByLabelText('Renombrar');
  await userEvent.clear(field);
  await userEvent.type(field, 'Empuje{Enter}');
  expect(argsOf(calls, 'rename_transition')).toEqual([{ id: 'extra', name: 'Empuje' }]);
  await fireEvent.contextMenu(await list().findByRole('button', { name: 'Empuje' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Duplicar' }));
  expect(argsOf(calls, 'add_transition')).toEqual([
    { name: 'Empuje (2)', kind: defaultKind('slide') },
  ]);
  await fireEvent.contextMenu(await list().findByRole('button', { name: 'Empuje (2)' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Propiedades' }));
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Empuje (2)' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Quitar' }));
  expect(argsOf(calls, 'remove_transition')).toEqual([{ id: 'new-1' }]);
  await fireEvent.contextMenu(list().getByRole('button', { name: 'Mover' }));
  expect(screen.getByRole('menuitem', { name: 'Renombrar' })).toBeDisabled();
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
  expect(argsOf(calls, 'configure_transition')).toEqual([]);
});

test('stored quick actions still have shortcut rows and readable labels', () => {
  const setup = withTransition(defaultKind('slide'), 'Lado');
  const section = hotkeySections({
    sources: setup.scenes.sources,
    scenes: setup.scenes.scenes,
    transitions: setup.transitions,
  }).find((item) => item.key === 'quick');
  expect(section?.rows.map((row) => row.label)).toEqual([
    'Corte',
    'Fundido 300 ms',
    'Fundido a negro',
  ]);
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

test('the default move edits matched, appearing and disappearing paths', async () => {
  const setup = richSetup();
  setup.transitions.current = 'move';
  const { calls } = transitionBackend(setup);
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
