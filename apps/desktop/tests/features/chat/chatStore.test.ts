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

test('a message with a known id replaces its line', () => {
  applyUpdate(message('g1'));
  applyUpdate({ ...message('g1'), text: 'Corazón × 3' });
  expect(chat.messages.map((m) => m.text)).toEqual(['Corazón × 3']);
});

test('members-only mode follows each platform', () => {
  chat.membersOnly = [];
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: true });
  expect(chat.membersOnly).toEqual(['youtube']);
  applyUpdate({ type: 'membersOnly', platform: 'youtube', on: false });
  expect(chat.membersOnly).toEqual([]);
});
