import { CHAT_LIMIT, applyUpdate, chat } from '$src/features/chat/chatStore.svelte';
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
  expect(chat.messages.some((m) => m.author === 'troll')).toBe(false);
});
