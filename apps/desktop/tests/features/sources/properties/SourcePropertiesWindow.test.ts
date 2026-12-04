import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SourcePropertiesWindow from '$src/features/sources/properties/SourcePropertiesWindow.svelte';
import type { Filter } from '$src/shared/bindings/Filter';
import type { FilterType } from '$src/shared/bindings/FilterType';
import { availableFilters } from '$src/features/sources/properties/availableFilters.svelte';
import { filterTypes } from '$src/features/sources/properties/filterTypes';
import type { Setup } from '$src/shared/bindings/Setup';
import { setups } from '$src/features/setups/setupStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend, sceneCommands } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { nextFrame } from '$tests/support/nextFrame';

const filter = (id: string, kind: Filter['kind']): Filter => ({ id, enabled: true, kind });

beforeEach(() => {
  availableFilters.clear();
  for (const type of Object.keys(filterTypes) as FilterType[]) availableFilters.add(type);
});
const adjust = { opacity: 1, contrast: 0, brightness: 0, gamma: 0 };

function withFilters(): Setup {
  const setup = richSetup();
  const cam = setup.scenes.sources[0];
  if (cam) {
    cam.filters = [
      filter('f1', {
        type: 'colorCorrection',
        gamma: 0,
        contrast: 0,
        brightness: 0,
        saturation: 0,
        hueShift: 0,
        opacity: 1,
        multiply: 0xffffffff,
        add: 0x000000ff,
      }),
      filter('f2', {
        type: 'chromaKey',
        color: 'green',
        similarity: 400,
        smoothness: 80,
        spill: 100,
        adjust,
      }),
      filter('f3', { type: 'lut', path: '', amount: 1, passthroughAlpha: false }),
      filter('f4', {
        type: 'cropPad',
        relative: true,
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
        width: 0,
        height: 0,
      }),
      filter('f5', { type: 'sharpen', amount: 0.08 }),
    ];
  }
  return setup;
}

function backend() {
  const current = withFilters();
  return fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [PluginCommand.DialogOpen]: () => '/looks/teal.cube',
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [],
  });
}

const commands = (calls: { command: string; args: Record<string, unknown> }[]) =>
  sceneCommands(calls);

const slide = (label: string, value: number) => {
  const input = screen.getByRole('slider', { name: label });
  fireEvent.input(input, { target: { value: String(value) } });
  fireEvent.change(input, { target: { value: String(value) } });
};

test('filters are added, edited per type, toggled, reordered and removed', async () => {
  const { calls } = backend();
  render(SourcePropertiesWindow, {
    setup: withFilters(),
    scene: 's1',
    item: 'cam-item',
    onclose: vi.fn(),
  });
  expect(screen.getByRole('dialog', { name: 'Cámara — propiedades y filtros' })).toBeVisible();
  slide('Brillo', 0.5);
  expect(screen.getByText('0,50')).toBeInTheDocument();
  slide('Opacidad', 0.4);
  await userEvent.click(screen.getByRole('button', { name: /Chroma key/ }));
  await userEvent.selectOptions(screen.getByLabelText('Tipo de color clave'), 'blue');
  expect(screen.queryByRole('option', { name: 'Rojo' })).not.toBeInTheDocument();
  slide('Similitud', 300);
  slide('Contraste', 1.5);
  await userEvent.click(screen.getByRole('button', { name: /^LUT/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Elegir archivo .cube' }));
  slide('Intensidad', 0.5);
  await userEvent.click(screen.getByRole('switch', { name: 'Conservar alfa' }));
  await userEvent.click(screen.getByRole('button', { name: /Recortar/ }));
  slide('Izquierda', -20);
  await userEvent.click(screen.getByRole('radio', { name: 'Absoluto' }));
  await userEvent.click(screen.getByRole('button', { name: /Nitidez/ }));
  slide('Intensidad', 0.8);
  await userEvent.click(screen.getByRole('switch', { name: 'Activar filtro' }));
  await userEvent.click(
    screen.getAllByRole('button', { name: 'Activar filtro' })[0] as HTMLElement,
  );
  await userEvent.click(screen.getAllByRole('button', { name: 'Quitar filtro' })[4] as HTMLElement);
  await userEvent.click(screen.getByRole('button', { name: 'Añadir filtro' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Nitidez' }));
  const sent = commands(calls);
  expect(sent).toContainEqual({
    op: 'updateFilter',
    source: 'cam',
    filter: {
      ...withFilters().scenes.sources[0]?.filters[0],
      kind: expect.objectContaining({ brightness: 0.5 }),
    },
  });
  expect(sent).toContainEqual(
    expect.objectContaining({
      filter: expect.objectContaining({ kind: expect.objectContaining({ color: 'blue' }) }),
    }),
  );
  expect(sent).toContainEqual(
    expect.objectContaining({
      filter: expect.objectContaining({
        kind: expect.objectContaining({ path: '/looks/teal.cube' }),
      }),
    }),
  );
  const kinds = sent.map((c) => (c as { filter?: { kind: object } }).filter?.kind);
  expect(kinds).toContainEqual(expect.objectContaining({ adjust: { ...adjust, contrast: 1.5 } }));
  expect(kinds).toContainEqual(expect.objectContaining({ passthroughAlpha: true }));
  expect(kinds).toContainEqual(expect.objectContaining({ relative: false }));
  expect(sent).toContainEqual({ op: 'removeFilter', source: 'cam', filter: 'f5' });
  expect(sent.at(-1)).toEqual({ op: 'addFilter', source: 'cam', filter: 'sharpen' });
});

test('properties save name and settings; the transform tab edits the item', async () => {
  const { calls } = backend();
  render(SourcePropertiesWindow, {
    setup: withFilters(),
    scene: 's1',
    item: 'cam-item',
    onclose: vi.fn(),
  });
  await userEvent.click(screen.getByRole('button', { name: /Propiedades/ }));
  const save = screen.getByRole('button', { name: 'Guardar cambios' });
  expect(save).toBeDisabled();
  const name = screen.getByLabelText('Nombre');
  await userEvent.clear(name);
  await userEvent.type(name, 'Cámara cenital');
  await userEvent.click(save);
  expect(commands(calls).at(-1)).toEqual({
    op: 'renameSource',
    source: 'cam',
    name: 'Cámara cenital',
  });
  await userEvent.click(screen.getByRole('button', { name: /Transformación/ }));
  await nextFrame();
  const layers = argsOf(calls, Command.SetPreviewLayers).at(-1)?.layers as {
    kind: { type: string };
  }[];
  expect(layers.map((l) => l.kind)).toContainEqual({ type: 'scene', scene: 's1' });
  const x = screen.getByLabelText('Posición X');
  await userEvent.clear(x);
  await userEvent.type(x, '120');
  x.blur();
  expect(commands(calls).at(-1)).toMatchObject({ op: 'setTransform', transform: { x: 120 } });
});

test('nothing renders for a missing item', () => {
  render(SourcePropertiesWindow, {
    setup: richSetup(),
    scene: 's1',
    item: 'missing',
    onclose: vi.fn(),
  });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('audio sources offer audio filters, the radio voice preset and their sliders', async () => {
  const current = richSetup();
  const mic = current.scenes.sources[1];
  if (mic) {
    mic.filters = [
      filter('a1', {
        type: 'compressor',
        ratio: 4,
        thresholdDb: -18,
        attackMs: 6,
        releaseMs: 60,
        outputGainDb: 0,
        sidechain: null,
      }),
      filter('a2', { type: 'polarity' }),
    ];
  }
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'mic-item',
    onclose: vi.fn(),
  });
  expect(screen.queryByRole('button', { name: /Transformación/ })).not.toBeInTheDocument();
  slide('Relación', 6);
  expect(screen.getByText('6:1')).toBeInTheDocument();
  slide('Ganancia de salida', 3);
  await userEvent.click(screen.getByRole('button', { name: /Invertir polaridad/ }));
  expect(screen.queryByRole('slider')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Voz de radio' }));
  await userEvent.click(screen.getByRole('button', { name: 'Añadir filtro' }));
  expect(screen.queryByRole('menuitem', { name: 'Nitidez' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('menuitem', { name: 'Excitador' }));
  const sent = commands(calls);
  expect(sent).toContainEqual(
    expect.objectContaining({
      filter: expect.objectContaining({ kind: expect.objectContaining({ ratio: 6 }) }),
    }),
  );
  expect(sent).toContainEqual({ op: 'applyPreset', source: 'mic', preset: 'radioVoice' });
  expect(sent.at(-1)).toEqual({ op: 'addFilter', source: 'mic', filter: 'exciter' });
});

test('audio filters choose presets, detectors, methods and a sidechain', async () => {
  const current = richSetup();
  const mic = current.scenes.sources[1];
  if (mic) {
    mic.filters = [
      filter('e1', {
        type: 'expander',
        preset: 'expander',
        ratio: 2,
        thresholdDb: -40,
        attackMs: 10,
        releaseMs: 50,
        outputGainDb: 0,
        detector: 'rms',
      }),
      filter('n1', {
        type: 'noiseSuppression',
        method: 'speex',
        suppressLevelDb: -30,
        intensity: 1,
      }),
      filter('c1', {
        type: 'compressor',
        ratio: 10,
        thresholdDb: -18,
        attackMs: 6,
        releaseMs: 60,
        outputGainDb: 0,
        sidechain: null,
      }),
    ];
  }
  setups.active = current;
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'mic-item',
    onclose: vi.fn(),
  });
  await userEvent.selectOptions(screen.getByLabelText('Preajuste'), 'gate');
  await userEvent.selectOptions(screen.getByLabelText('Detector'), 'peak');
  await userEvent.click(screen.getByRole('button', { name: /Supresión de ruido/ }));
  expect(screen.getByRole('slider', { name: 'Nivel de supresión' })).toBeInTheDocument();
  expect(screen.queryByRole('option', { name: 'NVIDIA' })).not.toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Método'), 'rnNoise');
  await userEvent.click(screen.getByRole('button', { name: /Compresor/ }));
  await userEvent.selectOptions(screen.getByLabelText('Fuente de sidechain'), 'mic');
  await userEvent.selectOptions(screen.getByLabelText('Fuente de sidechain'), '');
  const kinds = commands(calls).map((c) => (c as { filter?: { kind: object } }).filter?.kind);
  expect(kinds).toContainEqual(
    expect.objectContaining({ preset: 'gate', ratio: 10, releaseMs: 125 }),
  );
  expect(kinds).toContainEqual(expect.objectContaining({ detector: 'peak' }));
  expect(kinds).toContainEqual(expect.objectContaining({ method: 'rnNoise' }));
  expect(kinds).toContainEqual(expect.objectContaining({ sidechain: 'mic' }));
  expect(kinds.at(-1)).toEqual(expect.objectContaining({ sidechain: null }));
});

test('keys, mask, scroll and delay filters edit their settings', async () => {
  const current = richSetup();
  const cam = current.scenes.sources[0];
  if (cam) {
    cam.filters = [
      filter('v1', {
        type: 'colorKey',
        color: { custom: 0x3a7bd5ff },
        similarity: 80,
        smoothness: 50,
        adjust,
      }),
      filter('v2', {
        type: 'imageMask',
        path: '',
        mode: 'alphaFromAlpha',
        color: 0xffffffff,
        opacity: 1,
        stretch: false,
      }),
      filter('v3', { type: 'lumaKey', max: 1, maxSmooth: 0, min: 0, minSmooth: 0 }),
      filter('v4', {
        type: 'scroll',
        horizontal: 50,
        vertical: 0,
        looping: true,
        limitWidth: false,
        width: 100,
        limitHeight: false,
        height: 100,
      }),
      filter('v5', { type: 'renderDelay', ms: 100 }),
    ];
  }
  const { calls } = fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [PluginCommand.DialogOpen]: () => '/masks/logo.png',
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [],
  });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'cam-item',
    onclose: vi.fn(),
  });
  await userEvent.selectOptions(screen.getByLabelText('Tipo de color clave'), 'red');
  await fireEvent.change(screen.getByLabelText('Color clave'), { target: { value: '#ff0000' } });
  slide('Similitud', 120);
  await userEvent.click(screen.getByRole('button', { name: /Máscara de imagen/ }));
  await userEvent.click(screen.getByRole('button', { name: 'Elegir imagen' }));
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Modo' }), 'multiply');
  await fireEvent.change(screen.getByLabelText('Color'), { target: { value: '#00ff00' } });
  await userEvent.click(screen.getByRole('switch', { name: 'Estirar imagen' }));
  await userEvent.click(screen.getByRole('button', { name: /Luma key/ }));
  slide('Brillo mínimo', 0.4);
  await userEvent.click(screen.getByRole('button', { name: /Desplazamiento/ }));
  slide('Vertical', -100);
  expect(screen.getByText('-100 px/s')).toBeInTheDocument();
  expect(screen.queryByRole('slider', { name: 'Ancho' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('switch', { name: 'Limitar ancho' }));
  await userEvent.click(screen.getByRole('button', { name: /Retardo de imagen/ }));
  slide('Retardo', 200);
  const kinds = commands(calls).map(
    (c) => (c as { filter: { kind: Record<string, unknown> } }).filter.kind,
  );
  expect(kinds).toEqual([
    expect.objectContaining({ color: 'red' }),
    expect.objectContaining({ color: { custom: 0xff0000ff } }),
    expect.objectContaining({ similarity: 120 }),
    expect.objectContaining({ path: '/masks/logo.png' }),
    expect.objectContaining({ mode: 'multiply' }),
    expect.objectContaining({ color: 0x00ff00ff }),
    expect.objectContaining({ stretch: true }),
    expect.objectContaining({ min: 0.4 }),
    expect.objectContaining({ vertical: -100 }),
    expect.objectContaining({ limitWidth: true }),
    expect.objectContaining({ ms: 200 }),
  ]);
});

test('a source without filters shows only the add actions', async () => {
  const current = richSetup();
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'mic-item',
    onclose: vi.fn(),
  });
  expect(screen.queryByRole('list')).not.toBeInTheDocument();
  expect(screen.queryByRole('switch', { name: 'Activar filtro' })).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Añadir filtro' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Compresor' }));
  expect(commands(calls)).toEqual([{ op: 'addFilter', source: 'mic', filter: 'compressor' }]);
});

test('properties keep the saved camera instead of jumping to the first one', async () => {
  const current = richSetup();
  const cam = current.scenes.sources[0];
  if (cam)
    cam.kind = {
      type: 'camera',
      deviceId: '1',
      format: { type: 'preset', preset: 'high' },
      buffering: true,
    };
  fakeBackend({
    [Command.ApplySceneCommand]: () => current,
    [Command.CameraFormats]: () => ({ presets: [], modes: [] }),
    [Command.ListCameras]: () => [
      { id: '0', name: 'FaceTime' },
      { id: '1', name: 'LifeCam' },
    ],
  });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'cam-item',
    onclose: vi.fn(),
  });
  await userEvent.click(screen.getByRole('button', { name: /Propiedades/ }));
  const device = await screen.findByRole('combobox', { name: 'Dispositivo' });
  await screen.findByRole('option', { name: 'LifeCam' });
  expect(device).toHaveValue('1');
  expect(screen.getByRole('button', { name: 'Guardar cambios' })).toBeDisabled();
});

test('a monitor filter picks its device, keeps an unplugged one and sets its volume', async () => {
  const current = richSetup();
  const mic = current.scenes.sources[1];
  if (mic) mic.filters = [filter('m1', { type: 'monitor', device: 'gone', volume: 100 })];
  const { calls } = fakeBackend({ [Command.ApplySceneCommand]: () => current });
  render(SourcePropertiesWindow, {
    setup: current,
    scene: 's1',
    item: 'mic-item',
    onclose: vi.fn(),
  });
  const device = screen.getByLabelText('Dispositivo');
  await vi.waitFor(() => expect(screen.getByRole('option', { name: 'AirPods Pro' })).toBeDefined());
  expect(device).toHaveValue('gone');
  await userEvent.selectOptions(device, 'AirPods Pro');
  slide('Volumen', 50);
  expect(screen.getByText('50 %')).toBeInTheDocument();
  const kinds = commands(calls).map((c) => (c as { filter?: { kind: object } }).filter?.kind);
  expect(kinds).toContainEqual(expect.objectContaining({ device: 'airpods' }));
  expect(kinds).toContainEqual(expect.objectContaining({ volume: 50 }));
});
