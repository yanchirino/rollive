export const HotkeyScope = {
  /** Fires even while Rollive is in the background. */
  Global: 'global',
  App: 'app',
} as const;

export type HotkeyScope = (typeof HotkeyScope)[keyof typeof HotkeyScope];
