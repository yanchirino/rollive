export const View = {
  Studio: 'studio',
  Recordings: 'recordings',
  AddSource: 'addSource',
  Setups: 'setups',
  Settings: 'settings',
  Stats: 'stats',
  Wizard: 'wizard',
  Multiview: 'multiview',
  SourceProperties: 'sourceProperties',
  CreateScene: 'createScene',
  Mixer: 'mixer',
  AdvancedAudio: 'advancedAudio',
  Transitions: 'transitions',
} as const;

export type View = (typeof View)[keyof typeof View];
