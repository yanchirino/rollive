use super::extension_approval::ExtensionApproval;
use super::virtual_camera_state::VirtualCameraState;

/// What decides the virtual camera's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraFacts {
    pub supported: bool,
    pub signed: bool,
    pub approval: ExtensionApproval,
    pub active: bool,
}

impl CameraFacts {
    pub fn state(self) -> VirtualCameraState {
        match self {
            Self {
                supported: false, ..
            } => VirtualCameraState::Unavailable,
            Self { signed: false, .. } => VirtualCameraState::RequiresSigning,
            Self {
                approval: ExtensionApproval::Missing,
                ..
            } => VirtualCameraState::NotInstalled,
            Self {
                approval: ExtensionApproval::AwaitingApproval,
                ..
            } => VirtualCameraState::AwaitingApproval,
            Self { active: true, .. } => VirtualCameraState::Active,
            Self { .. } => VirtualCameraState::Ready,
        }
    }
}
