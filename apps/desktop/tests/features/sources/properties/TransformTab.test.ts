import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import TransformTab from '$src/features/sources/properties/TransformTab.svelte';
import SourcePropertiesWindow from '$src/features/sources/properties/SourcePropertiesWindow.svelte';
import { boxTransform } from '$src/features/transform/boxTransform';
import { sourceSizes } from '$src/features/sources/size/sourceSizes';
import { setups } from '$src/features/setups/setupStore.svelte';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { SceneItem } from '$src/shared/bindings/SceneItem';
import type { Setup } from '$src/shared/bindings/Setup';
import type { Transform } from '$src/shared/bindings/Transform';
import { at } from '$tests/support/at';
import { fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { sceneItem } from '$tests/support/sceneItem';
import { FULL_FRAME } from '$tests/support/fullFrame';

const canvas = { width: 1920, height: 1080 };

function mount(transform: Transform, scene = 's1', current: Setup = richSetup()) {
  setups.active = current;
  const backend = fakeBackend({ ['apply_scene_command']: () => current });
  const item: SceneItem = sceneItem('cam', transform);
  render(TransformTab, { scene, item, sources: current.scenes.sources, canvas });
  return () => sceneCommands(backend.calls);
}

const type = async (label: string, value: string) => {
  const field = screen.getByLabelText(label);
  await userEvent.clear(field);
  await userEvent.type(field, value);
  field.blur();
};
const grid = (name: string) => within(screen.getByRole('group', { name }));
const last = (commands: () => SceneCommand[]) =>
  (commands().at(-1) as { transform: Transform }).transform;

afterEach(() => sourceSizes.clear());

test('crop to box shows only for box types that overflow', async () => {
  for (const bounds of ['fit', 'stretch', 'maxSize'] as const) {
    const { unmount } = render(TransformTab, {
      scene: 's1',
      item: sceneItem('cam', { ...boxTransform(0, 0, 100, 100), bounds }),
      sources: richSetup().scenes.sources,
      canvas,
    });
    expect(screen.queryByRole('switch', { name: 'Recortar a la caja' })).not.toBeInTheDocument();
    unmount();
  }
  for (const bounds of ['fill', 'scaleToWidth', 'scaleToHeight'] as const) {
    const commands = mount({ ...boxTransform(0, 0, 100, 100), bounds });
    await userEvent.click(screen.getByRole('switch', { name: 'Recortar a la caja' }));
    expect(last(commands)).toMatchObject({ bounds, cropToBounds: true });
    document.body.innerHTML = '';
  }
});

test('position alignment, box alignment, box type and box size', async () => {
  const commands = mount(FULL_FRAME);
  await userEvent.click(
    grid('Alineación de la posición').getByRole('button', { name: 'Centro centro' }),
  );
  expect(last(commands)).toMatchObject({ posAlign: { x: 'center', y: 'center' } });
  await userEvent.click(
    grid('Alineación en la caja').getByRole('button', { name: 'Arriba izquierda' }),
  );
  expect(last(commands)).toMatchObject({ boundsAlign: { x: 'start', y: 'start' } });
  await userEvent.selectOptions(screen.getByLabelText('Tipo de caja delimitadora'), 'fill');
  expect(last(commands)).toMatchObject({ bounds: 'fill' });
  await type('Ancho', '1280');
  expect(last(commands)).toMatchObject({ width: 1280 });
  await type('Rotación', '15');
  expect(last(commands)).toMatchObject({ rotation: 15 });
});

test('scale is edited in percent and crop per side; reset clears everything', async () => {
  sourceSizes.set('cam', { width: 1920, height: 1440 });
  const native = {
    ...boxTransform(10, 20, 0, 0),
    bounds: 'none' as const,
    scaleX: 0.25,
    scaleY: 0.25,
  };
  const commands = mount({
    ...native,
    rotation: 20,
    crop: { left: 4, top: 0, right: 0, bottom: 0 },
  });
  expect(screen.getByText('1920×1440 → 479×360')).toBeInTheDocument();
  expect(screen.queryByLabelText('Ancho')).not.toBeInTheDocument();
  expect(screen.queryByRole('group', { name: 'Alineación en la caja' })).not.toBeInTheDocument();
  await type('Escala ancho', '50');
  expect(last(commands)).toMatchObject({ scaleX: 0.5 });
  await type('Recorte izquierdo', '30');
  expect(last(commands).crop).toEqual({ left: 30, top: 0, right: 0, bottom: 0 });
  await userEvent.click(screen.getByRole('button', { name: 'Restablecer' }));
  expect(last(commands)).toMatchObject({
    x: 0,
    y: 0,
    bounds: 'none',
    rotation: 0,
    scaleX: 1,
    posAlign: { x: 'start', y: 'start' },
    boundsAlign: { x: 'center', y: 'center' },
    cropToBounds: false,
    crop: { left: 0, top: 0, right: 0, bottom: 0 },
  });
});

test('a locked item is not edited', async () => {
  const current = richSetup();
  const backend = fakeBackend({ ['apply_scene_command']: () => current });
  render(TransformTab, {
    scene: 's1',
    item: sceneItem('cam', boxTransform(0, 0, 100, 100), { locked: true }),
    sources: current.scenes.sources,
    canvas,
  });
  await userEvent.click(screen.getByRole('button', { name: 'Restablecer' }));
  expect(sceneCommands(backend.calls)).toEqual([]);
});

test('editing an item inside a group refits the group', async () => {
  const current = richSetup();
  current.scenes.scenes.push({
    id: 'g1',
    name: 'Grupo 1',
    kind: 'group',
    items: [sceneItem('cam', boxTransform(0, 0, 100, 100))],
  });
  sourceSizes.set('cam', { width: 640, height: 480 });
  const commands = mount(boxTransform(0, 0, 100, 100), 'g1', current);
  await type('Posición X', '40');
  await vi.waitFor(() => expect(commands()).toHaveLength(2));
  expect(commands()).toEqual([
    {
      op: 'setTransform',
      scene: 'g1',
      item: 'cam-item',
      transform: expect.objectContaining({ x: 40 }),
    },
    { op: 'resizeGroup', scene: 'g1', sizes: [{ source: 'cam', width: 640, height: 480 }] },
  ]);
});

test('Edit transform opens the properties on the transform tab', () => {
  const current = richSetup();
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: at(at(current.scenes.scenes, 0).items, 0).id,
    initialTab: 'transform',
    onclose: vi.fn(),
  });
  expect(screen.getByRole('button', { name: /Transformación/ })).toHaveAttribute(
    'aria-current',
    'true',
  );
});

test('zoom scales both sides around the centre; quick actions frame the source', async () => {
  sourceSizes.set('cam', { width: 1920, height: 1080 });
  const half = { ...boxTransform(0, 0, 0, 0), bounds: 'none' as const, scaleX: 0.5, scaleY: 0.5 };
  const commands = mount(half);
  await type('Zoom', '100');
  expect(last(commands)).toMatchObject({ scaleX: 1, scaleY: 1, x: -480, y: -270 });
  const press = (name: string) => userEvent.click(screen.getByRole('button', { name }));
  await press('Llenar la pantalla');
  expect(last(commands)).toMatchObject({ bounds: 'fill', cropToBounds: false, width: 1920 });
  await press('Ajustar a la pantalla');
  expect(last(commands)).toMatchObject({ bounds: 'fit', width: 1920, height: 1080 });
  await press('Estirar a la pantalla');
  expect(last(commands)).toMatchObject({ bounds: 'stretch' });
  await press('Centrar');
  expect(last(commands)).toMatchObject({ x: 480, y: 270, scaleX: 0.5 });
});
