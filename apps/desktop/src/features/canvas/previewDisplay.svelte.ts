import { operate } from '$src/shared/ipc/operate';

/** Whether the main window paints its preview; turning it off saves the rendering. */
export const previewDisplay = $state({ enabled: true });

export async function setPreviewEnabled(enabled: boolean): Promise<void> {
  await operate('set_preview_enabled', { enabled });
  previewDisplay.enabled = enabled;
}
