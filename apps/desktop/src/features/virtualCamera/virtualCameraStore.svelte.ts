import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';
import { setups } from '../setups/setupStore.svelte';
import type { VirtualCameraStatus } from '$src/shared/bindings/VirtualCameraStatus';

export const camera = $state<{ status: VirtualCameraStatus; starting: boolean }>({
  status: { available: false, active: false, state: 'unavailable', output: { type: 'program' } },
  starting: false,
});

export async function refreshCamera(): Promise<void> {
  camera.status = await call(Command.VirtualCameraStatus, {});
}

export async function toggleCamera(): Promise<void> {
  if (camera.status.active) {
    camera.status = await call(Command.StopVirtualCamera, {});
    return;
  }
  camera.starting = true;
  try {
    camera.status = await call(Command.StartVirtualCamera, {});
  } finally {
    camera.starting = false;
  }
}

export async function setCameraOutput(output: VirtualCameraOutput): Promise<void> {
  setups.active = await call(Command.SetVirtualCameraOutput, { output });
  camera.status = { ...camera.status, output };
}
