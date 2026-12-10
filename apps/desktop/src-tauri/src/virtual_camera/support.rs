use rollive_setup::VirtualCameraOutput;

use crate::setups::support::SetupState;
use crate::shared::lock;

/// The System Settings pane where camera extensions are approved.
pub(crate) const EXTENSION_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.LoginItems-Settings.extension";

pub(crate) fn output(setups: &SetupState) -> VirtualCameraOutput {
    lock(setups)
        .active()
        .map_or_else(VirtualCameraOutput::default, |s| s.virtual_camera)
}
