import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';

export type VirtualCameraOutputKind = VirtualCameraOutput['type'];

export const VirtualCameraOutputKind = {
  Program: 'program',
  Preview: 'preview',
  Scene: 'scene',
  Source: 'source',
} as const satisfies Record<string, VirtualCameraOutputKind>;
