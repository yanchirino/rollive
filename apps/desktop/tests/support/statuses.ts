import type { RecordingStatus } from '$src/shared/bindings/RecordingStatus';
import type { StreamingStatus } from '$src/shared/bindings/StreamingStatus';
import type { VirtualCameraStatus } from '$src/shared/bindings/VirtualCameraStatus';

export const IDLE_RECORDING: RecordingStatus = {
  active: false,
  paused: false,
  startedAt: null,
  files: [],
  fallback: false,
  slowDisk: false,
};

export const IDLE_STREAMING: StreamingStatus = {
  active: false,
  startedAt: null,
  links: [],
  vertical: [],
  fallback: false,
};

export const READY_CAMERA: VirtualCameraStatus = {
  available: true,
  active: false,
  state: 'ready',
  output: { type: 'program' },
};

export const UNAVAILABLE_CAMERA: VirtualCameraStatus = {
  ...READY_CAMERA,
  available: false,
  state: 'unavailable',
};
