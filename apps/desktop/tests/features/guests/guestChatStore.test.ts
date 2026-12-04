import { render, screen } from '@testing-library/svelte';
import GuestChatPanel from '$src/features/guests/GuestChatPanel.svelte';
import {
  guestChat,
  receiveGuestChat,
  sendGuestChat,
  watchGuestChat,
} from '$src/features/guests/guestChatStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('collects guest lines and skips blank studio messages', async () => {
  guestChat.entries = [];
  const { calls } = fakeBackend({ [Command.SendGuestChat]: () => null });
  const stop = await watchGuestChat();
  receiveGuestChat({ author: 'Ana', text: 'hola' });
  await sendGuestChat('   ');
  await sendGuestChat(' qué tal ');
  expect(guestChat.entries).toEqual([
    { author: 'Ana', text: 'hola', mine: false, at: expect.any(Number) },
    { author: null, text: 'qué tal', mine: true, at: expect.any(Number) },
  ]);
  expect(argsOf(calls, Command.SendGuestChat)).toHaveLength(1);
  stop();
});

test('the panel lays guest chat out as a conversation, empty until someone writes', async () => {
  guestChat.entries = [];
  fakeBackend({ [Command.SendGuestChat]: () => null });
  render(GuestChatPanel);
  expect(screen.getByText('Sin mensajes')).toBeInTheDocument();
  receiveGuestChat({ author: 'Ana', text: 'hola' });
  receiveGuestChat({ author: 'Ana', text: '¿me oyes?' });
  await sendGuestChat('sí');
  expect(await screen.findByText('Hoy')).toBeInTheDocument();
  expect(screen.getAllByText('Ana')).toHaveLength(1);
  expect(screen.getByText('sí').closest('li')).toHaveClass('mine');
});
