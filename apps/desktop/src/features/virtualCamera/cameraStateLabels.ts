import type { MessageKey } from '$src/shared/i18n/types';
import type { VirtualCameraState } from '$src/shared/bindings/VirtualCameraState';

export const CAMERA_STATE_LABELS: Record<VirtualCameraState, MessageKey> = {
  unavailable: 'virtualCamera.state.unavailable',
  requiresSigning: 'virtualCamera.state.requiresSigning',
  notInstalled: 'virtualCamera.state.notInstalled',
  awaitingApproval: 'virtualCamera.state.awaitingApproval',
  ready: 'virtualCamera.state.ready',
  active: 'virtualCamera.state.active',
};
