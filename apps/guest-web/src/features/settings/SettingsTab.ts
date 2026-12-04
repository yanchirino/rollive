export const SettingsTab = {
  Audio: 'audio',
  Video: 'video',
} as const;

export type SettingsTab = (typeof SettingsTab)[keyof typeof SettingsTab];
