/** Window-bound commands that stay outside the operation catalog. */
export const Command = {
  SetPreviewLayers: 'set_preview_layers',
  ProjectorClick: 'projector_click',
  RemoteConnection: 'remote_connection',
} as const;

export type Command = (typeof Command)[keyof typeof Command];
