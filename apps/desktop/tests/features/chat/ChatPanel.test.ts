import { tick } from 'svelte';
import { render, screen } from '@testing-library/svelte';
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
    ['chat_accounts']: () => ['twitch'],
    ['send_chat']: () => null,
    ['delete_chat_message']: () => null,
    ['timeout_chat_user']: () => null,
  });
  await watchChat();
  applyUpdate(message('1'));
  applyUpdate({ ...message('2', 'bob', 'bob se suscribió'), kind: 'event' });
  render(ChatPanel, { destinations: [youtube, twitch] });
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
  chat.accounts = ['twitch'];
  applyUpdate(message('1'));
  render(ChatPanel, { destinations: [twitch] });
  const chip = screen.getByRole('button', { name: 'Twitch' });
  await userEvent.click(chip);
  expect(chip).toHaveAttribute('aria-pressed', 'false');
  expect(screen.queryByText('hola')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Escribe un mensaje…')).not.toBeInTheDocument();
  await userEvent.click(chip);
  expect(screen.getByText('hola')).toBeInTheDocument();
});

test('an empty chat shows a placeholder', () => {
  chat.messages = [];
  const { unmount } = render(ChatPanel, { destinations: [] });
  expect(screen.getByText('Sin chats')).toBeInTheDocument();
  unmount();
  render(ChatPanel, { destinations: [twitch] });
  expect(screen.getByText('Sin mensajes')).toBeInTheDocument();
});

test('YouTube authors are banned after confirming and can be unbanned', async () => {
  const youtube = destination({ id: 'y', platform: 'youtube', name: 'YouTube' });
  const { calls } = fakeBackend({
    ['ban_chat_user']: () => null,
    ['unban_chat_user']: () => null,
  });
  chat.accounts = ['youtube'];
  chat.banned = [];
  applyUpdate({ ...message('1', 'andres'), platform: 'youtube' });
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: true });
  render(ChatPanel, { destinations: [youtube] });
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
