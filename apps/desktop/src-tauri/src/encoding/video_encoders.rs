use std::sync::OnceLock;

use rollive_setup::EncoderId;

static AVAILABLE: OnceLock<Vec<EncoderId>> = OnceLock::new();

/// The video encoders that open on this machine, probed once.
pub fn video_encoders() -> Vec<EncoderId> {
    AVAILABLE
        .get_or_init(rollive_output::available_encoders)
        .clone()
}
