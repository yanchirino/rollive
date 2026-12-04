import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';

/** Whether the main window paints its preview; turning it off saves the rendering. */
export const previewDisplay = $state({ enabled: true });

export async function setPreviewEnabled(enabled: boolean): Promise<void> {
  await call(Command.SetPreviewEnabled, { enabled });
  previewDisplay.enabled = enabled;
}
