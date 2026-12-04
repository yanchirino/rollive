import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { SLIDESHOW_DEFAULTS } from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import SlideshowFields from '$src/features/sources/add/SlideshowFields.svelte';
import type { SlideshowSettings } from '$src/shared/bindings/SlideshowSettings';
import { PluginCommand } from '$tests/support/PluginCommand';
import { fakeBackend } from '$tests/support/backend';

function renderFields(settings: Partial<SlideshowSettings> = {}) {
  fakeBackend({
    [PluginCommand.DialogOpen]: (args) =>
      (args.options as { directory: boolean }).directory ? '/fotos' : ['/c.png'],
  });
  const props = $state({ slideshow: { ...structuredClone(SLIDESHOW_DEFAULTS), ...settings } });
  render(SlideshowFields, { props });
  return props;
}

const option = (name: string) => screen.getByRole('option', { name });

test('the image list adds folders and reorders and removes the selected file', async () => {
  const props = renderFields({ files: ['/a.png', '/b.png'] });
  const remove = screen.getByRole('button', { name: 'Quitar' });
  expect(remove).toBeDisabled();
  await userEvent.click(screen.getByRole('button', { name: 'Añadir carpeta' }));
  expect(props.slideshow.files).toEqual(['/a.png', '/b.png', '/fotos']);
  await userEvent.click(screen.getByRole('button', { name: 'b.png' }));
  expect(option('b.png')).toHaveAttribute('aria-selected', 'true');
  await userEvent.click(screen.getByRole('button', { name: 'Subir' }));
  expect(props.slideshow.files).toEqual(['/b.png', '/a.png', '/fotos']);
  expect(screen.getByRole('button', { name: 'Subir' })).toBeDisabled();
  await userEvent.click(screen.getByRole('button', { name: 'Bajar' }));
  expect(props.slideshow.files).toEqual(['/a.png', '/b.png', '/fotos']);
  await userEvent.click(remove);
  expect(props.slideshow.files).toEqual(['/a.png', '/fotos']);
  expect(option('fotos')).toHaveAttribute('aria-selected', 'true');
  await userEvent.click(screen.getByRole('button', { name: 'Quitar' }));
  await userEvent.click(screen.getByRole('button', { name: 'Quitar' }));
  expect(screen.getByText('Sin imágenes')).toBeInTheDocument();
});

test('timing, modes and the bounding size are editable', async () => {
  const props = renderFields({ width: 1000, height: 500 });
  expect(screen.getByLabelText('Tamaño de caja')).toHaveValue('1000×500');
  await userEvent.selectOptions(screen.getByLabelText('Tamaño de caja'), '1280×720');
  await userEvent.selectOptions(screen.getByLabelText('Transición'), 'swipe');
  await userEvent.selectOptions(screen.getByLabelText('Visibilidad'), 'pauseUnpause');
  await userEvent.click(screen.getByRole('radio', { name: 'Manual' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Aleatorio' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Ocultar al terminar' }));
  expect(props.slideshow).toMatchObject({
    width: 1280,
    height: 720,
    transition: 'swipe',
    behavior: 'pauseUnpause',
    mode: 'manual',
    playback: 'random',
    hideWhenDone: true,
  });
});
