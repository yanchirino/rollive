export const HotkeyGroup = {
  Output: 'output',
  Scenes: 'scenes',
  Audio: 'audio',
  Sources: 'sources',
  Chat: 'chat',
} as const;

export type HotkeyGroup = (typeof HotkeyGroup)[keyof typeof HotkeyGroup];
