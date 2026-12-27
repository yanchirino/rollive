import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { itemMenuItems } from '$src/features/sources/menu/itemMenuItems';
import ScenesPanel from '$src/features/scenes/ScenesPanel.svelte';
import StudioShell from '$src/features/studio/StudioShell.svelte';
import { StudioCanvas } from '$src/features/studio/StudioCanvas';
import { studio } from '$src/features/studio/studioStore.svelte';
import { setups } from '$src/features/setups/setupStore.svelte';
import { contextMenu } from '$src/shared/ui/contextMenuStore.svelte';
import { fakeBackend } from '$tests/support/backend';
import { richSetup, verticalSetup } from '$tests/support/collection';
import { labels } from '$tests/support/labels';

const shown = () => labels(contextMenu.open?.items);

afterEach(() => {
  contextMenu.open = null;
});

test('a scene opens a projector of itself from its context menu', async () => {
  const { calls } = fakeBackend({ ['open_projector']: () => 'projector-1' });
  render(ScenesPanel, { collection: richSetup().scenes });
  await userEvent.pointer({ keys: '[MouseRight]', target: screen.getByText('Pausa') });
  const projector = contextMenu.open?.items.at(-1);
  expect(projector?.label).toBe('Proyector');
  projector?.children?.[1]?.onselect?.();
  expect(calls.at(-1)).toEqual({
    command: 'open_projector',
    args: { kind: { type: 'scene', scene: 's3' }, monitor: null, window: null },
  });
});

test('a vertical scene offers the same context menu as a main one', async () => {
  const { calls } = fakeBackend({ ['open_projector']: () => 'projector-1' });
  const collection = verticalSetup().scenes;
  const menuOf = async (canvas: StudioCanvas) => {
    const { unmount } = render(ScenesPanel, { collection, canvas });
    await userEvent.pointer({ keys: '[MouseRight]', target: screen.getByText('Pantalla') });
    unmount();
    return shown();
  };
  const main = await menuOf(StudioCanvas.Main);
  expect(await menuOf(StudioCanvas.Vertical)).toEqual(main);
  contextMenu.open?.items.at(-1)?.children?.[1]?.onselect?.();
  expect(calls.at(-1)?.args).toEqual({
    kind: { type: 'scene', scene: 'v2' },
    monitor: null,
    window: null,
  });
});

test('visual items offer a source projector, audio items do not', () => {
  const { scenes } = richSetup();
  const scene = scenes.scenes[0];
  if (!scene) throw new Error('scene');
  const canvas = { width: 1920, height: 1080 };
  const menuOf = (index: number) => {
    const item = scene.items[index];
    if (!item) throw new Error('item');
    return labels(itemMenuItems({ collection: scenes, scene, item, canvas }));
  };
  expect(menuOf(0)).toContain('Proyector');
  expect(menuOf(1)).not.toContain('Proyector');
});

test('preview, program and the toolbar open projector menus', async () => {
  const current = richSetup();
  setups.active = current;
  studio.studioMode = true;
  render(StudioShell, { setup: current, onaddsource: vi.fn() });
  await userEvent.click(screen.getByRole('button', { name: 'Proyectores' }));
  expect(shown()).toEqual(['Vista previa', 'Programa', 'Escena', 'Fuente', 'Multivista']);
  const [preview, program] = document.querySelectorAll<HTMLElement>('.viewport');
  const projectors = ['Proyector a pantalla completa', 'Proyector en ventana'];
  for (const [view, items] of [
    [preview, [...projectors, 'Desactivar vista previa']],
    [program, projectors],
  ] as const) {
    if (!view) throw new Error('viewport');
    contextMenu.open = null;
    await userEvent.pointer({ keys: '[MouseRight]', target: view });
    expect(shown()).toEqual(items);
  }
});
