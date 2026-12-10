import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ThumbnailPicker from '$src/features/streaming/ThumbnailPicker.svelte';
import type { Thumbnail } from '$src/shared/bindings/Thumbnail';
import { PluginCommand } from '$tests/support/PluginCommand';
import { argsOf, fakeBackend } from '$tests/support/backend';

const GOOD: Thumbnail = { width: 1280, height: 720, bytes: 421_888, issue: null };

test('a valid image is chosen and shows its size', async () => {
  const chosen: (string | null)[] = [];
  fakeBackend({
    [PluginCommand.DialogOpen]: () => '/img/cover.png',
    ['inspect_thumbnail']: () => GOOD,
  });
  const view = render(ThumbnailPicker, {
    path: null,
    refused: false,
    onchange: (path: string | null) => chosen.push(path),
  });
  await userEvent.click(screen.getByRole('button', { name: 'Elegir imagen' }));
  expect(chosen).toEqual(['/img/cover.png']);
  await view.rerender({ path: '/img/cover.png', refused: false, onchange: () => {} });
  expect(await screen.findByText('1280 × 720 · 412.0 KB')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Miniatura' })).toBeInTheDocument();
});

test('an image over the limits is refused with the reason', async () => {
  const chosen: (string | null)[] = [];
  const { calls } = fakeBackend({
    [PluginCommand.DialogOpen]: () => '/img/huge.png',
    ['inspect_thumbnail']: () => ({ ...GOOD, bytes: 5_033_165, issue: 'tooHeavy' }),
  });
  render(ThumbnailPicker, {
    path: null,
    refused: false,
    onchange: (path: string | null) => chosen.push(path),
  });
  await userEvent.click(screen.getByRole('button', { name: 'Elegir imagen' }));
  expect(argsOf(calls, 'inspect_thumbnail')).toEqual([{ path: '/img/huge.png' }]);
  expect(chosen).toEqual([]);
  expect(screen.getByRole('alert')).toHaveTextContent('4.8 MB · máx. 2 MB, mín. 640 × 360 en 16:9');
});

test('a rejected replacement keeps the current thumbnail in view', async () => {
  fakeBackend({
    [PluginCommand.DialogOpen]: () => '/img/square.png',
    ['inspect_thumbnail']: (args) =>
      (args as { path: string }).path === '/img/square.png'
        ? { ...GOOD, width: 800, height: 800, issue: 'notWidescreen' }
        : GOOD,
  });
  render(ThumbnailPicker, { path: '/img/cover.png', refused: false, onchange: () => {} });
  await userEvent.click(screen.getByRole('button', { name: 'Cambiar miniatura' }));
  expect(screen.getByRole('img', { name: 'Miniatura' })).toBeInTheDocument();
  expect(screen.getByRole('alert')).toHaveTextContent('800 × 800 · máx. 2 MB');
});

test('small, square and unreadable files say why', async () => {
  let found: Thumbnail = { ...GOOD, width: 320, height: 180, issue: 'tooSmall' };
  fakeBackend({
    [PluginCommand.DialogOpen]: () => '/img/x.png',
    ['inspect_thumbnail']: () => found,
  });
  render(ThumbnailPicker, { path: null, refused: false, onchange: () => {} });
  const choose = screen.getByRole('button', { name: 'Elegir imagen' });
  await userEvent.click(choose);
  expect(screen.getByRole('alert')).toHaveTextContent('320 × 180 · máx. 2 MB');
  found = { ...GOOD, issue: 'unreadable' };
  await userEvent.click(choose);
  expect(screen.getByRole('alert')).toHaveTextContent('Solo imágenes JPG o PNG');
});

test('a chosen thumbnail is replaced or removed, and a refusal is shown', async () => {
  const chosen: (string | null)[] = [];
  fakeBackend({
    [PluginCommand.DialogOpen]: () => null,
    ['inspect_thumbnail']: () => GOOD,
  });
  const view = render(ThumbnailPicker, {
    path: '/img/cover.png',
    refused: false,
    onchange: (path: string | null) => chosen.push(path),
  });
  await userEvent.click(screen.getByRole('button', { name: 'Cambiar miniatura' }));
  expect(chosen).toEqual([]);
  expect(screen.getByRole('img', { name: 'Miniatura' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Quitar miniatura' }));
  expect(chosen).toEqual([null]);
  await view.rerender({ path: null, refused: true, onchange: () => {} });
  expect(screen.getByRole('alert')).toHaveTextContent(
    'Verifica tu canal de YouTube para usar miniaturas',
  );
});
