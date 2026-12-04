/** A Twitch chat message from `author`. */
export const message = (id: string, author = 'ana', text = 'hola') =>
  ({
    type: 'message',
    id,
    platform: 'twitch',
    author,
    authorId: `${author}-id`,
    text,
    kind: 'message',
  }) as const;
