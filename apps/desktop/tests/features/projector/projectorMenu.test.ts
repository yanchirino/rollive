import { projectorMenu, projectorTargets } from '$src/features/projector/projectorMenu';
import { loadMonitors, projectorMonitors } from '$src/features/projector/projectorMonitors.svelte';
import { projectorsMenu } from '$src/features/projector/projectorsMenu';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { labels } from '$tests/support/labels';

const MONITORS = [
  { name: 'Studio Display', x: 0, y: 0 },
  { name: '', x: 2560, y: 0 },
];

afterEach(() => {
  projectorMonitors.list = [];
});

test('opens full screen on a listed display or in a window', async () => {
  const { calls } = fakeBackend({
    [Command.ListMonitors]: () => MONITORS,
    [Command.OpenProjector]: () => 'projector-1',
  });
  await loadMonitors();
  const [fullscreen, windowed] = projectorTargets({ type: 'program' });
  expect(labels(fullscreen?.children)).toEqual(['Pantalla 1 · Studio Display', 'Pantalla 2']);
  fullscreen?.children?.[1]?.onselect?.();
  windowed?.onselect?.();
  const opened = argsOf(calls, Command.OpenProjector);
  expect(opened).toEqual([
    { kind: { type: 'program' }, monitor: MONITORS[1], window: null },
    { kind: { type: 'program' }, monitor: null, window: null },
  ]);
});

test('full screen is unavailable until a display is known', () => {
  const menu = projectorMenu({ type: 'preview' }, true);
  expect(menu.label).toBe('Proyector');
  expect(menu.separated).toBe(true);
  expect(menu.children?.[0]?.disabled).toBe(true);
});

test('lists every kind of projector with scenes and visual sources', () => {
  const setup = richSetup();
  const menu = projectorsMenu(setup.scenes);
  expect(labels(menu)).toEqual(['Vista previa', 'Programa', 'Escena', 'Fuente', 'Multivista']);
  expect(labels(menu[2]?.children)).toEqual(['Conversación', 'Pantalla', 'Pausa']);
  expect(labels(menu[3]?.children)).toEqual(['Cámara']);
  const empty = projectorsMenu({ ...setup.scenes, scenes: [], sources: [] });
  expect(empty[2]?.disabled).toBe(true);
  expect(empty[3]?.disabled).toBe(true);
});
