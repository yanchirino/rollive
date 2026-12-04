import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ChatPanel from '$src/features/chat/ChatPanel.svelte';
import { applyUpdate, chat, watchChat } from '$src/features/chat/chatStore.svelte';
import { message } from '$tests/features/chat/chatMessage';
import { destination } from '$tests/support/fixtures';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';

const twitch = destination({ id: 't', platform: 'twitch', name: 'Twitch', channel: 'chan' });

beforeEach(() => {
  chat.messages = [];
  chat.accounts = [];
});

test('connects the account, then sends to the shown platforms', async () => {
  let accounts: string[] = [];
  const { calls } = fakeBackend({
    [Command.ChatAccounts]: () => accounts,
    [Command.ConnectAccount]: () => {
      accounts = ['twitch'];
      return { ...DEFAULT_PREFS, destinations: [twitch] };
    },
    [Command.SendChat]: () => null,
    [Command.DeleteChatMessage]: () => null,
    [Command.TimeoutChatUser]: () => null,
  });
  await watchChat();
  applyUpdate(message('1'));
  applyUpdate({ ...message('2', 'bob', 'bob se suscribió'), kind: 'event' });
  render(ChatPanel, { destinations: [twitch] });
  expect(screen.getByText('hola')).toBeInTheDocument();
  expect(screen.getByText('bob se suscribió').closest('li')).toHaveClass('event');
  await userEvent.click(screen.getByRole('button', { name: 'Conectar con Twitch' }));
  const input = await screen.findByLabelText('Escribe un mensaje…');
  await userEvent.click(screen.getByRole('button', { name: 'Enviar' }));
  await userEvent.type(input, 'saludos');
  await userEvent.click(screen.getByRole('button', { name: 'Enviar' }));
  expect(argsOf(calls, Command.SendChat)[0]).toEqual({
    text: 'saludos',
    platforms: ['twitch'],
  });
  expect(input).toHaveValue('');
  await userEvent.click(screen.getByRole('button', { name: 'Borrar mensaje' }));
  await userEvent.click(screen.getByRole('button', { name: 'Silenciar a ana 10 min' }));
  const sent = calls.map((c) => [c.command, c.args]);
  expect(sent).toContainEqual([Command.DeleteChatMessage, { platform: 'twitch', id: '1' }]);
  expect(sent).toContainEqual([
    Command.TimeoutChatUser,
    { platform: 'twitch', authorId: 'ana-id' },
  ]);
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
