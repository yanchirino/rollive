import type { ChatUpdate } from '$src/shared/bindings/ChatUpdate';

/** A Twitch chat message from `author`. */
export const message = (
  id: string,
  author = 'ana',
  text = 'hola',
): Extract<ChatUpdate, { type: 'message' }> => ({
  type: 'message',
  id,
  platform: 'twitch',
  author,
  authorId: `${author}-id`,
  parts: [{ type: 'text', text }],
  color: null,
  badges: [],
  amount: null,
  kind: 'message',
});
