import { operate } from '$src/shared/ipc/operate';
import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';
import { setups } from '../setups/setupStore.svelte';
import type { VirtualCameraStatus } from '$src/shared/bindings/VirtualCameraStatus';

export const camera = $state<{ status: VirtualCameraStatus; starting: boolean }>({
  status: { available: false, active: false, state: 'unavailable', output: { type: 'program' } },
  starting: false,
});

export async function refreshCamera(): Promise<void> {
  camera.status = await operate('virtual_camera_status', {});
}

export async function toggleCamera(): Promise<void> {
  if (camera.status.active) {
    camera.status = await operate('stop_virtual_camera', {});
    return;
  }
  camera.starting = true;
  try {
    camera.status = await operate('start_virtual_camera', {});
  } finally {
    camera.starting = false;
  }
}

export async function setCameraOutput(output: VirtualCameraOutput): Promise<void> {
  setups.active = await operate('set_virtual_camera_output', { output });
  camera.status = { ...camera.status, output };
}
