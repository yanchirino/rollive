import {
  CHAT_LIMIT,
  ECHO_WINDOW_MS,
  applyUpdate,
  chat,
  isOwnLine,
  sendChat,
  type OwnLine,
} from '$src/features/chat/chatStore.svelte';
import { fakeBackend } from '$tests/support/backend';
import { message } from '$tests/features/chat/chatMessage';

beforeEach(() => {
  chat.messages = [];
});

test('updates add, delete and clear messages within the limit', () => {
  for (let i = 0; i < CHAT_LIMIT + 2; i += 1) applyUpdate(message(String(i)));
  expect(chat.messages).toHaveLength(CHAT_LIMIT);
  expect(chat.messages[0]?.id).toBe('2');
  applyUpdate({ type: 'deleted', platform: 'twitch', id: '2' });
  expect(chat.messages[0]?.id).toBe('3');
  applyUpdate(message('x', 'troll'));
  applyUpdate({ type: 'cleared', platform: 'twitch', author: 'troll' });
  expect(chat.messages.some((m) => !isOwnLine(m) && m.author === 'troll')).toBe(false);
});

test('a message with a known id replaces its line', () => {
  applyUpdate(message('g1'));
  applyUpdate(message('g1', 'ana', 'Corazón × 3'));
  expect(chat.messages.map((m) => !isOwnLine(m) && m.parts)).toEqual([
    [{ type: 'text', text: 'Corazón × 3' }],
  ]);
});

test('members-only mode follows each platform', () => {
  chat.membersOnly = [];
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: true });
  expect(chat.membersOnly).toEqual(['youtube']);
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: false });
  expect(chat.membersOnly).toEqual([]);
});

const own = () => chat.messages.find(isOwnLine) as OwnLine;
const states = () => own().deliveries.map((d) => [d.platform, d.state, d.error]);

test('our message is one line whose platforms confirm as they answer and echo', async () => {
  fakeBackend({
    ['send_chat']: () => [
      { platform: 'twitch', error: null },
      { platform: 'kick', error: 'too fast' },
    ],
  });
  const sending = sendChat('gracias.', ['twitch', 'kick', 'youtube']);
  expect(states()).toEqual([
    ['twitch', 'sending', null],
    ['kick', 'sending', null],
    ['youtube', 'sending', null],
  ]);
  applyUpdate({ ...message('e1', 'Yo', '  gracias. '), platform: 'youtube' });
  expect(states()[2]).toEqual(['youtube', 'confirmed', null]);
  await sending;
  expect(states()).toEqual([
    ['twitch', 'confirmed', null],
    ['kick', 'failed', 'too fast'],
    ['youtube', 'confirmed', null],
  ]);
  applyUpdate(message('e2', 'Yo', 'gracias.'));
  applyUpdate(message('e3', 'ana', 'gracias.'));
  expect(chat.messages.map((m) => m.id)).toEqual(['own-1', 'e3']);
});

test('a refused request fails every platform and late echoes stay as lines', async () => {
  fakeBackend({
    ['send_chat']: () => {
      throw new Error('offline');
    },
  });
  vi.useFakeTimers();
  await sendChat('hola', ['twitch']);
  expect(states()).toEqual([['twitch', 'failed', 'Error: offline']]);
  vi.advanceTimersByTime(ECHO_WINDOW_MS);
  applyUpdate(message('late'));
  vi.useRealTimers();
  expect(chat.messages).toHaveLength(2);
});
