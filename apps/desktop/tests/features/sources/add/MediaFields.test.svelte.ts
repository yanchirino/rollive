import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { MEDIA_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import MediaFields from '$src/features/sources/add/MediaFields.svelte';
import type { MediaSettings } from '$src/shared/bindings/MediaSettings';
import { typeInto } from '$tests/support/typeInto';

function renderFields() {
  const props = $state({ media: structuredClone(MEDIA_DEFAULTS) as MediaSettings });
  render(MediaFields, { props });
  return props;
}

test('a network input edits its stream settings within range', async () => {
  const props = renderFields();
  await userEvent.click(screen.getByRole('switch', { name: 'Archivo local' }));
  expect(screen.queryByRole('switch', { name: 'Repetir' })).not.toBeInTheDocument();
  await userEvent.type(screen.getByRole('textbox', { name: 'URL' }), 'rtmp://cam');
  await userEvent.type(screen.getByRole('textbox', { name: 'Formato de entrada' }), 'flv');
  await typeInto('Búfer de red', '40');
  await typeInto('Retraso de reconexión', '0');
  await userEvent.click(screen.getByRole('switch', { name: 'Buscable' }));
  await userEvent.type(
    screen.getByRole('textbox', { name: 'Opciones FFmpeg' }),
    'rtsp_transport=tcp',
  );
  expect(props.media.input).toEqual({
    type: 'network',
    url: 'rtmp://cam',
    format: 'flv',
    bufferingMb: 16,
    reconnectDelaySec: 1,
    seekable: true,
    ffmpegOptions: 'rtsp_transport=tcp',
  });
  await userEvent.click(screen.getByRole('switch', { name: 'Archivo local' }));
  expect(props.media.input).toEqual({ type: 'localFile', path: '' });
});

test('playback options and colour handling are editable', async () => {
  const props = renderFields();
  for (const name of [
    'Reiniciar al activarse',
    'Mostrar nada al terminar',
    'Cerrar archivo cuando esté inactivo',
    'Usar decodificación por hardware',
    'Alfa lineal',
  ]) {
    await userEvent.click(screen.getByRole('switch', { name }));
  }
  await userEvent.selectOptions(screen.getByLabelText('Rango de color YUV'), 'full');
  expect(props.media).toMatchObject({
    restartOnActivate: false,
    clearOnMediaEnd: false,
    closeWhenInactive: true,
    hwDecode: true,
    linearAlpha: true,
    colorRange: 'full',
  });
});
