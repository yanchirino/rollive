export const HotkeyGroup = {
  Output: 'output',
  Scenes: 'scenes',
  Audio: 'audio',
  Sources: 'sources',
} as const;

export type HotkeyGroup = (typeof HotkeyGroup)[keyof typeof HotkeyGroup];
