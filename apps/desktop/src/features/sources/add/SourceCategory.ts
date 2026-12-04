export const SourceCategory = {
  All: 'all',
  Capture: 'capture',
  Video: 'video',
  Audio: 'audio',
  Media: 'media',
  Graphics: 'graphics',
  Network: 'network',
  Organization: 'organization',
} as const;

export type SourceCategory = (typeof SourceCategory)[keyof typeof SourceCategory];
