export const SceneTemplate = {
  Empty: 'empty',
  FullCamera: 'fullCamera',
  TwoPeople: 'twoPeople',
  ScreenCamera: 'screenCamera',
  ScreenOnly: 'screenOnly',
} as const;

export type SceneTemplate = (typeof SceneTemplate)[keyof typeof SceneTemplate];
