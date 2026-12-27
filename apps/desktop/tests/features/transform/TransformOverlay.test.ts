import { fireEvent, render, screen } from '@testing-library/svelte';
import TransformOverlay from '$src/features/transform/TransformOverlay.svelte';
import ContextMenu from '$src/shared/ui/ContextMenu.svelte';
import { select, selection } from '$src/features/transform/selection.svelte';
import { boxTransform } from '$src/features/transform/boxTransform';
import { sourceSizes } from '$src/features/sources/size/sourceSizes';
import type { Setup } from '$src/shared/bindings/Setup';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';
import { source } from '$tests/support/source';
import { CHAT_OVERLAY_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';

const canvas = { width: 1920, height: 1080 };

function mount(current: Setup, onlyFirst = true) {
  const backend = fakeBackend({ ['apply_scene_command']: () => current });
  const scene = at(current.scenes.scenes, 0);
  render(ContextMenu);
  render(TransformOverlay, {
    scene: onlyFirst ? { ...scene, items: [at(scene.items, 0)] } : scene,
    collection: current.scenes,
    canvas,
  });
  const commands = () => sceneCommands(backend.calls);
  return { commands };
}

/** Two camera items: a 200×100 box at (100, 100) and another at (1000, 600). */
function twoItems(): Setup {
  const current = richSetup();
  const scene = at(current.scenes.scenes, 0);
  scene.items = [
    sceneItem('cam', boxTransform(100, 100, 200, 100), { id: 'a' }),
    sceneItem('cam', boxTransform(1000, 600, 200, 100), { id: 'b' }),
  ];
  return current;
}

beforeEach(() => select('s1', []));

const item = (n: number) => screen.getByRole('button', { name: `item-${n}` });
const overlay = () => screen.getByRole('toolbar');

test('dragging an item commits one setTransform', async () => {
  const { commands } = mount(richSetup());
  await fireEvent.pointerDown(item(0), { clientX: 0, clientY: 0 });
  expect(selection.items).toEqual(['cam-item']);
  await fireEvent.pointerMove(window, { clientX: 300, clientY: 200 });
  await fireEvent.pointerUp(window);
  expect(commands()).toEqual([
    {
      op: 'setTransform',
      scene: 's1',
      item: 'cam-item',
      transform: expect.objectContaining({ x: 300, y: 200 }),
    },
  ]);
});

function handle(name: string): Element {
  const el = document.querySelector(`[data-handle="${name}"]`);
  if (!el) throw new Error(name);
  return el;
}

async function gesture(name: string, to: { clientX: number; clientY: number }, keys = {}) {
  await fireEvent.pointerDown(item(0));
  await fireEvent.pointerUp(window);
  await fireEvent.pointerDown(handle(name), { clientX: 0, clientY: 0, ...keys });
  await fireEvent.pointerMove(window, { ...to, ...keys });
  await fireEvent.pointerUp(window);
}

const lastTransform = (commands: () => unknown[]) =>
  (commands().at(-1) as { transform: Record<string, unknown> }).transform;

test('edge handle resizes', async () => {
  const { commands } = mount(richSetup());
  await gesture('e', { clientX: -100, clientY: 0 });
  expect(lastTransform(commands)).toMatchObject({ width: 1820 });
});

test('alt edge crops', async () => {
  const { commands } = mount(richSetup());
  await gesture('w', { clientX: 50, clientY: 0 }, { altKey: true });
  expect(lastTransform(commands)).toMatchObject({ crop: expect.objectContaining({ left: 50 }) });
});

test('rotate handle snaps with shift', async () => {
  const { commands } = mount(richSetup());
  await gesture('rotate', { clientX: 1920, clientY: 540 }, { shiftKey: true });
  expect(lastTransform(commands)).toMatchObject({ rotation: 90 });
});

test('clicking empty canvas clears selection and pointerup without drag is a no-op', async () => {
  const { commands } = mount(richSetup());
  select('s1', ['cam-item']);
  await fireEvent.pointerUp(window);
  await fireEvent.pointerMove(window, { clientX: 5, clientY: 5 });
  await fireEvent.pointerDown(overlay());
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual([]);
  expect(commands()).toEqual([]);
});

test('control-click adds items and dragging one moves every selected item', async () => {
  const { commands } = mount(twoItems(), false);
  await fireEvent.pointerDown(item(0));
  await fireEvent.pointerUp(window);
  await fireEvent.pointerDown(item(1), { ctrlKey: true });
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['a', 'b']);
  expect(document.querySelector('.joint')).not.toBeNull();
  await fireEvent.pointerDown(item(1), { clientX: 0, clientY: 0 });
  await fireEvent.pointerMove(window, { clientX: 50, clientY: 0, ctrlKey: true });
  await fireEvent.pointerUp(window);
  expect(commands()).toEqual([
    {
      op: 'setTransforms',
      scene: 's1',
      items: [
        { item: 'a', transform: expect.objectContaining({ x: 150, y: 100 }) },
        { item: 'b', transform: expect.objectContaining({ x: 1050, y: 600 }) },
      ],
    },
  ]);
  await fireEvent.pointerDown(item(0), { ctrlKey: true });
  expect(selection.items).toEqual(['b']);
});

test('a plain click on one of several selected items keeps only that one', async () => {
  mount(twoItems(), false);
  select('s1', ['a', 'b']);
  await fireEvent.pointerDown(item(0));
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['a']);
});

test('dragging over empty canvas selects what the rectangle touches; Shift adds', async () => {
  mount(twoItems(), false);
  await fireEvent.pointerDown(overlay(), { clientX: 0, clientY: 0 });
  await fireEvent.pointerMove(window, { clientX: 150, clientY: 150 });
  expect(document.querySelector('.band')).not.toBeNull();
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['a']);
  await fireEvent.pointerDown(overlay(), { clientX: 1100, clientY: 1000, shiftKey: true });
  await fireEvent.pointerMove(window, { clientX: 1900, clientY: 650 });
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['a', 'b']);
  await fireEvent.pointerDown(overlay(), { clientX: 0, clientY: 0, ctrlKey: true });
  await fireEvent.pointerMove(window, { clientX: 150, clientY: 150 });
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['b']);
});

test('arrow keys nudge the selection one pixel, ten with Shift', async () => {
  const { commands } = mount(twoItems(), false);
  select('s1', ['a', 'b']);
  await fireEvent.keyDown(overlay(), { key: 'ArrowRight', shiftKey: true });
  await fireEvent.keyDown(overlay(), { key: 'ArrowUp' });
  await fireEvent.keyDown(overlay(), { key: 'Enter' });
  const [right, up] = commands() as { items: { transform: { x: number; y: number } }[] }[];
  expect(right?.items.map((i) => i.transform.x)).toEqual([110, 1010]);
  expect(up?.items.map((i) => i.transform.y)).toEqual([99, 599]);
  expect(commands()).toHaveLength(2);
});

test('a locked item is selected but never moved', async () => {
  const current = twoItems();
  const scene = at(current.scenes.scenes, 0);
  scene.items = [{ ...at(scene.items, 0), locked: true }];
  const { commands } = mount(current);
  await fireEvent.pointerDown(item(0), { clientX: 0, clientY: 0 });
  await fireEvent.pointerMove(window, { clientX: 40, clientY: 0 });
  await fireEvent.pointerUp(window);
  expect(selection.items).toEqual(['a']);
  expect(commands()).toEqual([]);
  expect(document.querySelector('[data-handle]')).toBeNull();
});

test('audio-only sources get no frame and right click opens the item menu', async () => {
  const { commands } = mount(richSetup(), false);
  expect(screen.queryByRole('button', { name: 'item-1' })).not.toBeInTheDocument();
  await fireEvent.contextMenu(item(0));
  expect(selection.items).toEqual(['cam-item']);
  expect(screen.getByRole('menuitem', { name: 'Enviar al fondo' })).toBeDisabled();
  await fireEvent.click(screen.getByRole('menuitem', { name: 'Traer al frente' }));
  expect(commands()).toEqual([{ op: 'moveItem', scene: 's1', item: 'cam-item', to: 1 }]);
});

test('a selected item without a box shows its source size, scene size and spacing', async () => {
  const current = richSetup();
  const scene = at(current.scenes.scenes, 0);
  const cam = at(scene.items, 0);
  cam.transform = {
    ...cam.transform,
    x: 100,
    y: 50,
    bounds: 'none' as const,
    scaleX: 0.5,
    scaleY: 0.5,
  };
  sourceSizes.set('cam', { width: 1280, height: 720 });
  mount(current);
  await fireEvent.pointerDown(item(0));
  await fireEvent.pointerUp(window);
  expect(screen.getByText('1280×720 → 640×360')).toBeInTheDocument();
  for (const px of ['50 px', '670 px', '100 px', '1180 px'])
    expect(screen.getByText(px)).toBeInTheDocument();
  sourceSizes.delete('cam');
});

test('resizing a chat source stretches freely and moves the size into its page', async () => {
  const current = richSetup();
  current.scenes.sources.push(source('chat', 'Chat', { type: 'chat', ...CHAT_OVERLAY_DEFAULTS }));
  at(current.scenes.scenes, 0).items = [
    sceneItem('chat', { ...boxTransform(0, 0, 0, 0), bounds: 'none' }),
  ];
  sourceSizes.set('chat', { width: 400, height: 600 });
  const { commands } = mount(current);
  await gesture('w', { clientX: -200, clientY: 0 });
  sourceSizes.clear();
  expect(commands()).toEqual([
    {
      op: 'updateSource',
      source: 'chat',
      kind: expect.objectContaining({ type: 'chat', width: 600, height: 600 }),
    },
    expect.objectContaining({
      op: 'setTransform',
      transform: expect.objectContaining({ scaleX: 1, scaleY: 1, x: -200 }),
    }),
  ]);
});

test('a click on the only selected item deselects it; a move, a menu or a shaky click does not', async () => {
  mount(richSetup());
  const press = async (at: object, to?: object) => {
    await fireEvent.pointerDown(item(0), { clientX: 0, clientY: 0, ...at });
    if (to) await fireEvent.pointerMove(window, to);
    await fireEvent.pointerUp(window);
  };
  await press({});
  expect(selection.items).toEqual(['cam-item']);
  await press({}, { clientX: 300, clientY: 200 });
  expect(selection.items).toEqual(['cam-item']);
  await press({ button: 2 });
  expect(selection.items).toEqual(['cam-item']);
  await press({}, { clientX: 1, clientY: 1 });
  expect(selection.items).toEqual([]);
});

test('scrolling over the selected source zooms it around the pointer as one undo step', async () => {
  vi.useFakeTimers();
  const { commands } = mount(richSetup());
  sourceSizes.set('cam', { width: 1920, height: 1080 });
  await fireEvent.wheel(overlay(), { deltaY: -100, clientX: 400, clientY: 300 });
  await vi.runAllTimersAsync();
  expect(commands()).toEqual([]);
  select('s1', ['cam-item']);
  await fireEvent.wheel(overlay(), { deltaY: -100, clientX: 400, clientY: 300 });
  await fireEvent.wheel(overlay(), { deltaY: -100, clientX: 400, clientY: 300 });
  await vi.runAllTimersAsync();
  vi.useRealTimers();
  sourceSizes.clear();
  expect(commands()).toHaveLength(1);
  const zoomed = lastTransform(commands) as { scaleX: number; x: number; y: number };
  expect(zoomed.scaleX).toBeCloseTo(Math.exp(0.3));
  expect(zoomed.x).toBeCloseTo(400 * (1 - Math.exp(0.3)));
  expect(zoomed.y).toBeCloseTo(300 * (1 - Math.exp(0.3)));
});

test('a trackpad pinch zooms the selected source', async () => {
  const { commands } = mount(richSetup());
  select('s1', ['cam-item']);
  const step = (type: string, scale: number) =>
    fireEvent(
      overlay(),
      Object.assign(new Event(type, { bubbles: true, cancelable: true }), {
        scale,
        clientX: 0,
        clientY: 0,
      }),
    );
  await step('gesturestart', 1);
  await step('gesturechange', 1.5);
  await step('gesturechange', 2);
  await vi.waitFor(() => expect(commands()).toHaveLength(1));
  expect(lastTransform(commands)).toMatchObject({ width: 3840, height: 2160 });
});

test('a cropped side of the selection is marked', async () => {
  const current = richSetup();
  const cam = at(at(current.scenes.scenes, 0).items, 0);
  cam.transform = { ...cam.transform, crop: { left: 40, top: 0, right: 0, bottom: 0 } };
  mount(current);
  expect(item(0)).toHaveClass('crop-left');
  expect(item(0)).not.toHaveClass('crop-right');
});
