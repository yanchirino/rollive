import { openChats } from '$tests/support/chatAccounts';
import { tick } from 'svelte';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ChatPanel from '$src/features/chat/ChatPanel.svelte';
import { applyUpdate, chat, watchChat } from '$src/features/chat/chatStore.svelte';
import { message } from '$tests/features/chat/chatMessage';
import { destination } from '$tests/support/fixtures';
import { argsOf, fakeBackend } from '$tests/support/backend';

const twitch = destination({ id: 't', platform: 'twitch', name: 'Twitch', channel: 'chan' });

beforeEach(() => {
  chat.messages = [];
  chat.accounts = [];
});

test('reads without an account and sends only where signed in', async () => {
  const youtube = destination({ id: 'y', platform: 'youtube', name: 'YouTube' });
  const { calls } = fakeBackend({
    ['chat_accounts']: () => openChats('twitch'),
    ['send_chat']: () => [],
    ['delete_chat_message']: () => null,
    ['timeout_chat_user']: () => null,
  });
  await watchChat();
  applyUpdate(message('1'));
  applyUpdate({ ...message('2', 'bob', 'bob se suscribió'), kind: 'event' });
  render(ChatPanel, { destinations: [youtube, twitch], featuredShown: true });
  expect(screen.getByText('hola')).toBeInTheDocument();
  expect(screen.getByText('bob se suscribió').closest('li')).toHaveClass('event');
  expect(screen.queryByRole('button', { name: /Conectar/ })).not.toBeInTheDocument();
  const input = await screen.findByLabelText('Escribe un mensaje…');
  await userEvent.click(screen.getByRole('button', { name: 'Enviar' }));
  await userEvent.type(input, 'saludos');
  await userEvent.click(screen.getByRole('button', { name: 'Enviar' }));
  expect(argsOf(calls, 'send_chat')[0]).toEqual({
    text: 'saludos',
    platforms: ['twitch'],
  });
  expect(input).toHaveValue('');
  await userEvent.click(screen.getByRole('button', { name: 'Borrar mensaje' }));
  await userEvent.click(screen.getByRole('button', { name: 'Silenciar a ana 10 min' }));
  const sent = calls.map((c) => [c.command, c.args]);
  expect(sent).toContainEqual(['delete_chat_message', { platform: 'twitch', id: '1' }]);
  expect(sent).toContainEqual(['timeout_chat_user', { platform: 'twitch', authorId: 'ana-id' }]);
});

test('chips filter the platforms shown', async () => {
  chat.accounts = openChats('twitch');
  applyUpdate(message('1'));
  render(ChatPanel, { destinations: [twitch], featuredShown: true });
  const chip = screen.getByRole('button', { name: 'Twitch' });
  await userEvent.click(chip);
  expect(chip).toHaveAttribute('aria-pressed', 'false');
  expect(screen.queryByText('hola')).not.toBeInTheDocument();
  expect(screen.getByLabelText('Escribe un mensaje…')).toBeDisabled();
  await userEvent.click(chip);
  expect(screen.getByText('hola')).toBeInTheDocument();
});

test('an empty chat shows a placeholder', () => {
  chat.messages = [];
  const { unmount } = render(ChatPanel, { destinations: [], featuredShown: true });
  expect(screen.getByText('Sin chats')).toBeInTheDocument();
  unmount();
  render(ChatPanel, { destinations: [twitch], featuredShown: true });
  expect(screen.getByText('Sin mensajes')).toBeInTheDocument();
});

test('YouTube authors are banned after confirming and can be unbanned', async () => {
  const youtube = destination({ id: 'y', platform: 'youtube', name: 'YouTube' });
  const { calls } = fakeBackend({
    ['ban_chat_user']: () => null,
    ['unban_chat_user']: () => null,
  });
  chat.accounts = openChats('youtube');
  chat.banned = [];
  applyUpdate({ ...message('1', 'andres'), platform: 'youtube' });
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: true });
  render(ChatPanel, { destinations: [youtube], featuredShown: true });
  expect(screen.getByText('YouTube · Solo miembros')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Banear a andres' }));
  await userEvent.click(screen.getByRole('button', { name: 'Cancelar' }));
  expect(argsOf(calls, 'ban_chat_user')).toHaveLength(0);
  await userEvent.click(screen.getByRole('button', { name: 'Banear a andres' }));
  await userEvent.click(screen.getByRole('button', { name: 'Banear' }));
  expect(argsOf(calls, 'ban_chat_user')).toEqual([{ platform: 'youtube', authorId: 'andres-id' }]);
  applyUpdate({ type: 'cleared', platform: 'youtube', author: 'andres' });
  await tick();
  expect(screen.queryByText('hola')).toBeNull();
  await userEvent.click(await screen.findByRole('button', { name: 'Quitar ban' }));
  expect(argsOf(calls, 'unban_chat_user')).toHaveLength(1);
  expect(screen.queryByText('andres está baneado')).toBeNull();
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: false });
});

test('a reloaded panel starts from the lines already received', async () => {
  const line = message('7', 'lucia');
  fakeBackend({ ['chat_history']: () => [line] });
  chat.messages = [];
  await watchChat();
  expect(chat.messages.map((m) => m.id)).toEqual(['7']);
});

test('emotes, badges, colors and amounts are drawn as the platform sends them', async () => {
  const kappa = 'https://static-cdn.jtvnw.net/emoticons/v2/25/default/dark/1.0';
  applyUpdate({
    ...message('1', 'nightowl'),
    parts: [
      { type: 'text', text: 'jajaja ' },
      { type: 'emote', name: 'Kappa', url: kappa },
      { type: 'emote', name: 'face blue smiling', url: null },
    ],
    color: '#B48CFF',
    badges: [
      { role: 'member', label: 'subscriber', image: 'sub.png' },
      { role: 'moderator', label: 'moderator', image: null },
      { role: 'other', label: 'OG', image: null },
    ],
  });
  applyUpdate({ ...message('2', 'mira', '¡Sigue así!'), platform: 'youtube', amount: '5,00 €' });
  render(ChatPanel, {
    destinations: [twitch, destination({ id: 'y', platform: 'youtube', name: 'YouTube' })],
    featuredShown: true,
  });
  const emote = screen.getByRole('img', { name: 'Kappa' });
  expect(emote).toHaveAttribute('src', kappa);
  expect(screen.getByText('face blue smiling')).toHaveClass('pill');
  expect(screen.getByRole('img', { name: 'Miembro' })).toHaveAttribute('src', 'sub.png');
  expect(screen.getByRole('img', { name: 'Moderador' })).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'OG' })).toBeInTheDocument();
  expect(screen.getByText('nightowl')).toHaveStyle({ color: '#B48CFF' });
  expect(screen.getByText('5,00 €').closest('li')).toHaveClass('paid', 'youtube');
  await fireEvent.error(emote);
  expect(screen.getByText('Kappa')).toHaveClass('pill');
});

test('our lines read «Tú» with each platform and the reason a platform refused', async () => {
  const kick = destination({ id: 'k', platform: 'kick', name: 'Kick', channel: 'chan' });
  fakeBackend({ ['send_chat']: () => [{ platform: 'kick', error: 'too fast' }] });
  chat.accounts = openChats('twitch', 'kick');
  render(ChatPanel, { destinations: [twitch, kick], featuredShown: true });
  await userEvent.type(await screen.findByLabelText('Escribe un mensaje…'), 'gracias.');
  await userEvent.click(screen.getByRole('button', { name: 'Enviar' }));
  expect(await screen.findByRole('img', { name: 'Kick: too fast' })).toHaveClass('failed');
  expect(screen.getByRole('img', { name: 'Twitch' })).toHaveClass('confirmed');
  expect(screen.getByText('gracias.')).toBeInTheDocument();
  applyUpdate({
    ...message('9', 'chan', 'desde la web'),
    badges: [{ role: 'owner', label: 'broadcaster', image: null }],
  });
  await tick();
  const web = screen.getByText('desde la web').closest('li');
  expect(web).toHaveTextContent('Tú');
  expect(web?.querySelector('.tools')).toBeNull();
  expect(screen.getAllByText('Tú')).toHaveLength(2);
});

test('one emoji picker for every platform and the shortest length limit', async () => {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
  const youtube = destination({ id: 'y', platform: 'youtube', name: 'YouTube' });
  const { calls } = fakeBackend({ ['send_chat']: () => [] });
  chat.accounts = openChats('twitch', 'youtube');
  render(ChatPanel, { destinations: [twitch, youtube], featuredShown: true });
  const input = await screen.findByLabelText('Escribe un mensaje…');
  expect(input).toHaveAttribute('maxlength', '200');
  await userEvent.type(input, 'hola ');
  await userEvent.click(screen.getByRole('button', { name: 'Emojis' }));
  await userEvent.type(screen.getByLabelText('Buscar emoji'), 'pulgar hacia arriba');
  await userEvent.click(await screen.findByRole('button', { name: 'pulgar hacia arriba' }));
  expect(input).toHaveValue('hola 👍');
  expect(screen.queryByRole('dialog', { name: 'Emojis' })).toBeNull();
  expect(screen.getByText(String(200 - 'hola 👍'.length))).toBeInTheDocument();
  await userEvent.type(input, ' a{Enter}');
  expect(argsOf(calls, 'send_chat')[0]).toEqual({
    text: 'hola 👍 a',
    platforms: ['twitch', 'youtube'],
  });
  expect(input).toHaveValue('');
  await userEvent.click(screen.getByRole('button', { name: 'YouTube' }));
  expect(input).toHaveAttribute('maxlength', '500');
});

test('closed chats keep the input but leave them out of the send', async () => {
  const youtube = destination({ id: 'y', platform: 'youtube', name: 'YouTube' });
  const kick = destination({ id: 'k', platform: 'kick', name: 'Kick', channel: 'rollive' });
  chat.accounts = [
    { platform: 'youtube', reach: 'notLive' },
    { platform: 'kick', reach: 'expired' },
  ];
  render(ChatPanel, { destinations: [youtube, kick], featuredShown: true });
  expect(screen.getByLabelText('Escribe un mensaje…')).toBeDisabled();
  expect(
    screen.getByRole('img', { name: 'Sin directo: YouTube no tiene chat' }),
  ).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Reconecta la cuenta en Destinos' })).toBeInTheDocument();
  applyUpdate({ type: 'reach', platform: 'kick', reach: 'open' });
  const input = screen.getByLabelText('Escribe un mensaje…');
  await waitFor(() => expect(input).toBeEnabled());
  expect(screen.getByRole('img', { name: 'Se envía a Kick' })).toBeInTheDocument();
});
