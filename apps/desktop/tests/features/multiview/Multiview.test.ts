import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { mockWindows } from '@tauri-apps/api/mocks';
import Multiview from '$src/features/multiview/Multiview.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { studio } from '$src/features/studio/studioStore.svelte';
import type { MultiviewCell } from '$src/shared/bindings/MultiviewCell';
import type { MultiviewPrefs } from '$src/shared/bindings/MultiviewPrefs';
import { contextMenu } from '$src/shared/ui/contextMenuStore.svelte';
import { argsOf, DEFAULT_PREFS, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { PluginCommand } from '$tests/support/PluginCommand';

const HALF = 0.5;
const CELLS: MultiviewCell[] = [
  { tile: { type: 'preview' }, x: 0, y: 0, width: HALF, height: HALF },
  { tile: { type: 'program' }, x: HALF, y: 0, width: HALF, height: HALF },
  { tile: { type: 'scene', index: 2 }, x: 0, y: HALF, width: HALF, height: HALF },
  { tile: { type: 'scene', index: 7 }, x: HALF, y: HALF, width: HALF, height: HALF },
];

function setPrefs(multiview: Partial<MultiviewPrefs>) {
  prefs.value = { ...DEFAULT_PREFS, multiview: { ...DEFAULT_PREFS.multiview, ...multiview } };
}

afterEach(() => {
  prefs.value = null;
  studio.studioMode = false;
  contextMenu.open = null;
});

test('lays out the cells, cues, takes, goes full screen and closes', async () => {
  const current = richSetup();
  setPrefs({});
  studio.studioMode = true;
  const { calls } = fakeBackend({
    ['apply_scene_command']: () => current,
    ['multiview_layout_cells']: () => CELLS,
    [PluginCommand.SetFullscreen]: () => null,
  });
  mockWindows('main');
  const onclose = vi.fn();
  render(Multiview, { setup: current, onclose });
  expect(screen.getByText('Fundido · 300 ms')).toBeInTheDocument();
  const tile = await screen.findByRole('button', { name: '3 · Pausa' });
  expect(screen.getByText('Vista previa · Pantalla')).toBeInTheDocument();
  expect(screen.getByText('Programa · Conversación')).toBeInTheDocument();
  expect(document.querySelectorAll('.areas')).toHaveLength(1);
  expect(document.querySelectorAll('.empty')).toHaveLength(1);
  await userEvent.click(tile);
  await userEvent.dblClick(tile);
  const commands = sceneCommands(calls);
  expect(commands[0]).toEqual({ op: 'setPreview', scene: 's3' });
  expect(commands.at(-1)).toEqual({ op: 'take', scene: 's3' });
  expect(calls).toContainEqual({
    command: 'multiview_layout_cells',
    args: { layout: 'horizontalTop8' },
  });
  await userEvent.click(screen.getByRole('button', { name: 'Pantalla completa' }));
  expect(calls.at(-1)).toMatchObject({
    command: PluginCommand.SetFullscreen,
    args: { value: true },
  });
  await userEvent.keyboard('{Escape}');
  expect(calls.at(-1)).toMatchObject({
    command: PluginCommand.SetFullscreen,
    args: { value: false },
  });
  expect(onclose).toHaveBeenCalled();
});

test('outside studio mode a click cuts and a double click does not take', async () => {
  const current = richSetup();
  setPrefs({ labels: false, safeArea: false });
  const { calls } = fakeBackend({
    ['apply_scene_command']: () => current,
    ['multiview_layout_cells']: () => CELLS,
  });
  render(Multiview, { setup: current, onclose: vi.fn() });
  const tile = await screen.findByRole('button', { name: '3 · Pausa' });
  expect(screen.queryByText('3 · Pausa')).not.toBeInTheDocument();
  expect(document.querySelector('.areas')).toBeNull();
  await userEvent.dblClick(tile);
  expect(sceneCommands(calls)).toEqual([
    { op: 'setProgram', scene: 's3' },
    { op: 'setProgram', scene: 's3' },
  ]);
});

test('without click to switch the scenes do nothing', async () => {
  const current = richSetup();
  setPrefs({ clickToSwitch: false });
  studio.studioMode = true;
  const { calls } = fakeBackend({ ['multiview_layout_cells']: () => CELLS });
  render(Multiview, { setup: current, onclose: vi.fn() });
  expect(await screen.findByRole('button', { name: '3 · Pausa' })).toBeDisabled();
  expect(calls.some((c) => c.command === 'apply_scene_command')).toBe(false);
});

test('options and the layout picker save the multiview preferences', async () => {
  const current = richSetup();
  setPrefs({});
  const { calls } = fakeBackend({});
  const saved = () => argsOf(calls, 'set_app_prefs').at(-1);
  render(Multiview, { setup: current, onclose: vi.fn() });
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Diseño' }), 'scenesOnly9');
  expect(saved()).toMatchObject({ prefs: { multiview: { layout: 'scenesOnly9' } } });
  await userEvent.click(screen.getByRole('button', { name: 'Opciones de multivista' }));
  const options = screen.getByRole('group', { name: 'Opciones de multivista' });
  await userEvent.click(within(options).getByRole('switch', { name: 'Mostrar etiquetas' }));
  expect(saved()).toMatchObject({
    prefs: { multiview: { labels: false, layout: 'scenesOnly9' } },
  });
  await userEvent.click(document.body);
  expect(screen.queryByRole('group', { name: 'Opciones de multivista' })).not.toBeInTheDocument();
});

test('cut and stinger show only their name; right click offers a projector', async () => {
  const current = richSetup();
  fakeBackend({ ['multiview_layout_cells']: () => CELLS });
  const transitions = {
    ...current.transitions,
    list: [...current.transitions.list, { id: 'cut', name: '', kind: { type: 'cut' as const } }],
  };
  render(Multiview, {
    setup: { ...current, transitions: { ...transitions, current: 'cut' } },
    onclose: vi.fn(),
  });
  expect(screen.getByText('Corte')).toBeInTheDocument();
  const tile = await screen.findByRole('button', { name: '3 · Pausa' });
  await userEvent.pointer({ keys: '[MouseRight]', target: tile });
  expect(contextMenu.open?.items.map((i) => i.label)).toEqual([
    'Proyector a pantalla completa',
    'Proyector en ventana',
  ]);
  screen.getByRole('button', { name: 'Cerrar' }).click();
});
