use rollive_setup::VirtualCameraOutput;
use serde::Serialize;

use super::camera_facts::CameraFacts;
use super::virtual_camera_state::VirtualCameraState;

/// Whether the virtual camera can run, whether it is on, and what it publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct VirtualCameraStatus {
    pub available: bool,
    pub active: bool,
    pub state: VirtualCameraState,
    pub output: VirtualCameraOutput,
}

impl VirtualCameraStatus {
    pub fn of(facts: CameraFacts, output: VirtualCameraOutput) -> Self {
        let state = facts.state();
        Self {
            available: matches!(
                state,
                VirtualCameraState::Ready | VirtualCameraState::Active
            ),
            active: state == VirtualCameraState::Active,
            state,
            output,
        }
    }
}
