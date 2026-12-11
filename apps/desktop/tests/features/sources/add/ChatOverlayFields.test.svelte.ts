import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ChatOverlayFields from '$src/features/sources/add/ChatOverlayFields.svelte';
import FeaturedFields from '$src/features/sources/add/FeaturedFields.svelte';
import {
  CHAT_OVERLAY_DEFAULTS,
  FEATURED_DEFAULTS,
} from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import { fakeBackend } from '$tests/support/backend';
import { typeInto } from '$tests/support/typeInto';

test('chat source edits style, platforms, lines, fade and background opacity', async () => {
  fakeBackend({ ['browser_available']: () => false });
  const props = $state({ chat: structuredClone(CHAT_OVERLAY_DEFAULTS) });
  render(ChatOverlayFields, { props });
  expect(await screen.findByText('Navegador no disponible en esta versión')).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText('Estilo'), 'minimal');
  await userEvent.click(screen.getByRole('button', { name: 'YouTube' }));
  await userEvent.click(screen.getByRole('button', { name: 'YouTube' }));
  await userEvent.click(screen.getByRole('button', { name: 'Twitch' }));
  await typeInto('Líneas', '99');
  await typeInto('Desvanecer', '0');
  await typeInto('Opacidad', '100');
  expect(props.chat).toMatchObject({
    style: 'minimal',
    platforms: ['youtube', 'kick'],
    maxLines: 50,
    fadeS: 0,
    background: 0x0b0d10ff,
  });
});

test('featured source edits style and accent', async () => {
  fakeBackend({});
  const props = $state({ featured: structuredClone(FEATURED_DEFAULTS) });
  render(FeaturedFields, { props });
  await userEvent.selectOptions(screen.getByLabelText('Estilo'), 'panel');
  expect(screen.getByLabelText('Acento')).toHaveValue('#00aeff');
  expect(props.featured.style).toBe('panel');
});

test('overlay sources take their page size within the backend range', async () => {
  const props = $state({ featured: structuredClone(FEATURED_DEFAULTS) });
  render(FeaturedFields, { props });
  await typeInto('Ancho', '5000');
  await typeInto('Alto', '240');
  expect(props.featured).toMatchObject({ width: 4096, height: 240 });
});
