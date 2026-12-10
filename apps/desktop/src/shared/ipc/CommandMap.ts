import type { PreviewLayer } from '$src/shared/bindings/PreviewLayer';
import type { Connection } from '$src/shared/bindings/Connection';
import { Command } from './Command';

export interface CommandMap {
  [Command.SetPreviewLayers]: { args: { layers: PreviewLayer[] }; result: null };
  [Command.ProjectorClick]: { args: { x: number; y: number; double: boolean }; result: null };
  [Command.RemoteConnection]: { args: Record<string, never>; result: Connection | null };
}
