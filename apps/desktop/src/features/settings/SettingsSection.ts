export const SettingsSection = {
  General: 'general',
  Output: 'output',
  Audio: 'audio',
  Video: 'video',
  Hotkeys: 'hotkeys',
  Accounts: 'accounts',
  Accessibility: 'accessibility',
  Advanced: 'advanced',
} as const;

export type SettingsSection = (typeof SettingsSection)[keyof typeof SettingsSection];
