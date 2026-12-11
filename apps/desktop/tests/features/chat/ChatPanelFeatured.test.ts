import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ChatPanel from '$src/features/chat/ChatPanel.svelte';
import { applyUpdate, chat, watchChat } from '$src/features/chat/chatStore.svelte';
import { featured, watchFeatured } from '$src/features/chat/featuredStore.svelte';
import type { ChatMessage } from '$src/shared/bindings/ChatMessage';
import { message } from '$tests/features/chat/chatMessage';
import { openChats } from '$tests/support/chatAccounts';
import { destination } from '$tests/support/fixtures';
import { argsOf, fakeBackend } from '$tests/support/backend';

const twitch = destination({ id: 't', platform: 'twitch', name: 'Twitch', channel: 'chan' });
const first: ChatMessage = { ...message('1', 'eva') };
const second: ChatMessage = { ...message('2', 'toño', 'no puede ser') };

beforeEach(() => {
  chat.messages = [];
  chat.accounts = [];
  featured.state = { current: null, waiting: [], remainingMs: null };
});

test('features a message and marks those on screen and in line', async () => {
  const { calls } = fakeBackend({
    ['chat_accounts']: () => openChats('twitch'),
    ['feature_chat_message']: () => null,
    ['withdraw_featured']: () => null,
  });
  await watchChat();
  await watchFeatured();
  applyUpdate(message('1', 'eva'));
  applyUpdate(message('2', 'toño', 'no puede ser'));
  applyUpdate(message('3', 'mira', 'gran directo'));
  featured.state = {
    current: first,
    waiting: [second],
    remainingMs: null,
  };
  render(ChatPanel, { destinations: [twitch], featuredShown: true });
  expect(await screen.findByText('En pantalla')).toBeInTheDocument();
  expect(screen.getByText('En cola · 1')).toBeInTheDocument();
  expect(screen.getAllByRole('button', { name: 'Destacar' })).toHaveLength(1);
  await userEvent.click(screen.getByRole('button', { name: 'Destacar' }));
  expect(argsOf(calls, 'feature_chat_message')[0]).toEqual({ platform: 'twitch', id: '3' });
  await userEvent.click(screen.getByText('En pantalla'));
  expect(argsOf(calls, 'withdraw_featured')[0]).toEqual({ platform: 'twitch', id: '1' });
});

test('warns when no featured-message source reaches the program', async () => {
  fakeBackend({ ['chat_accounts']: () => openChats('twitch') });
  await watchChat();
  applyUpdate(message('1'));
  render(ChatPanel, { destinations: [twitch], featuredShown: false });
  const button = await screen.findByRole('button', {
    name: 'Destacar · Ninguna fuente de destacado en programa',
  });
  expect(button).toHaveClass('warning');
});

test('follows new lines only while the reader is at the end', async () => {
  fakeBackend({ ['chat_accounts']: () => openChats('twitch') });
  await watchChat();
  applyUpdate(message('1'));
  render(ChatPanel, { destinations: [twitch], featuredShown: true });
  const list = screen.getByRole('list', { name: 'Chat' });
  Object.defineProperty(list, 'scrollHeight', { configurable: true, value: 900 });
  Object.defineProperty(list, 'clientHeight', { configurable: true, value: 300 });
  applyUpdate(message('2'));
  await waitFor(() => expect(list.scrollTop).toBe(900));
  list.scrollTop = 100;
  list.dispatchEvent(new Event('scroll'));
  applyUpdate(message('3'));
  await new Promise((done) => setTimeout(done));
  expect(list.scrollTop).toBe(100);
});
