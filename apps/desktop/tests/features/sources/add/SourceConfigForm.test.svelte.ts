import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { DEFAULT_CONFIG, type SourceConfig } from '$src/features/sources/add/SourceConfig';
import SourceConfigForm from '$src/features/sources/add/SourceConfigForm.svelte';
import type { SourceTypeId } from '$src/features/sources/add/SourceTypeId';
import { Command } from '$src/shared/ipc/Command';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';
import { typeInto } from '$tests/support/typeInto';

function renderForm(type: SourceTypeId, opened: unknown = '/tmp/a.png') {
  fakeBackend({
    [Command.ListWindows]: () => [{ id: '7', title: 'Doc', app: 'Pages' }],
    [Command.ListCameras]: () => [],
    [Command.CameraFormats]: () => ({
      presets: ['high', 'low', '1280x720'],
      modes: [
        { width: 1920, height: 1440, fps: 60 },
        { width: 1280, height: 720, fps: 30 },
      ],
    }),
    [PluginCommand.DialogOpen]: () => opened,
  });
  const config: SourceConfig = $state(structuredClone(DEFAULT_CONFIG));
  render(SourceConfigForm, { props: { type, config, scenes: richSetup().scenes.scenes } });
  return config;
}

test('window capture picks from the window list', async () => {
  const config = renderForm('window');
  await userEvent.click(screen.getByRole('radio', { name: 'Ventana' }));
  expect(await screen.findByRole('option', { name: '[Pages] Doc' })).toBeInTheDocument();
  expect(config.deviceId).toBe('7');
});

test('app audio lists applications', async () => {
  renderForm('appAudio');
  expect(await screen.findByRole('option', { name: 'Pages' })).toBeInTheDocument();
});

test('camera offers a default device and a preset or an exact mode', async () => {
  const config = renderForm('camera');
  expect(await screen.findByRole('option', { name: 'Predeterminado' })).toBeInTheDocument();
  expect(await screen.findByRole('option', { name: '1280×720' })).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Preset'), 'low');
  expect(config.cameraFormat).toEqual({ type: 'preset', preset: 'low' });
  await userEvent.click(screen.getByRole('radio', { name: 'Modo exacto' }));
  expect(config.cameraFormat).toEqual({ type: 'mode', width: 1920, height: 1440, fps: 60 });
  await userEvent.selectOptions(screen.getByLabelText('Modo'), '1280×720 · 30 fps');
  expect(config.cameraFormat).toEqual({ type: 'mode', width: 1280, height: 720, fps: 30 });
  await userEvent.click(screen.getByRole('radio', { name: 'Preset' }));
  expect(config.cameraFormat).toEqual({ type: 'preset', preset: 'high' });
});

test('image chooses a file and its loading options', async () => {
  const config = renderForm('image');
  await userEvent.click(screen.getByRole('button', { name: 'Examinar' }));
  expect(await screen.findByText('/tmp/a.png')).toBeInTheDocument();
  expect(config.image.path).toBe('/tmp/a.png');
  await userEvent.click(screen.getByRole('switch', { name: 'Descargar cuando no se vea' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Alfa lineal' }));
  expect(config.image).toMatchObject({ unloadWhenHidden: true, linearAlpha: true });
});

test('media chooses a file, loops and sets its speed', async () => {
  const config = renderForm('media', '/tmp/v.mp4');
  await userEvent.click(screen.getByRole('button', { name: 'Examinar' }));
  expect(await screen.findByText('/tmp/v.mp4')).toBeInTheDocument();
  expect(config.media.input).toEqual({ type: 'localFile', path: '/tmp/v.mp4' });
  expect(config.media.looped).toBe(false);
  await userEvent.click(screen.getByRole('switch', { name: 'Repetir' }));
  expect(config.media.looped).toBe(true);
  await typeInto('Velocidad', '500');
  expect(config.media.speedPercent).toBe(200);
});

test('slideshow lists the chosen images', async () => {
  const config = renderForm('slideshow', ['/a.png', '/b.png']);
  expect(screen.getByText('Sin imágenes')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Añadir imágenes' }));
  expect(await screen.findByRole('option', { name: 'b.png' })).toBeInTheDocument();
  expect(config.slideshow.files).toEqual(['/a.png', '/b.png']);
  await typeInto('Tiempo entre diapositivas', '10');
  expect(config.slideshow.slideTimeMs).toBe(50);
});

test('text has content, size and gradient colours', async () => {
  const config = renderForm('text');
  await userEvent.type(screen.getByRole('textbox', { name: 'Texto' }), 'Hola');
  expect(config.textSource.input).toEqual({ type: 'manual', text: 'Hola' });
  expect(config.textSource.font.size).toBe(256);
  await typeInto('Tamaño', '72');
  expect(config.textSource.font.size).toBe(72);
  await fireEvent.input(screen.getByLabelText('Color 2'), { target: { value: '#ff0000' } });
  expect(config.textSource.color2).toBe(0xff0000ff);
  expect(screen.getByText('#FF0000')).toBeInTheDocument();
});

test('browser shows its fields', async () => {
  renderForm('browser');
  expect(screen.getByRole('textbox', { name: 'URL' })).toHaveValue('');
  expect(screen.getByRole('spinbutton', { name: 'Ancho' })).toHaveValue(800);
});

test('colour sources keep their colour field', async () => {
  const config = renderForm('color');
  await fireEvent.input(screen.getByLabelText('Color'), { target: { value: '#00ff00' } });
  expect(config.rgba).toBe(0x00ff00ff);
});

test('scene lists other scenes', async () => {
  renderForm('scene');
  expect(screen.getByRole('option', { name: 'Pausa' })).toBeInTheDocument();
});
