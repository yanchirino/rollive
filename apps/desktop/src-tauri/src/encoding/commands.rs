#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::sync::OnceLock;

use rollive_setup::{COMMON_FRAME_RATES, EncoderId, FrameRate, VideoEncoderSettings};

static AVAILABLE: OnceLock<Vec<EncoderId>> = OnceLock::new();

/// Video encoders that open on this machine, probed once.
#[tauri::command]
pub fn video_encoders() -> Vec<EncoderId> {
    AVAILABLE
        .get_or_init(rollive_output::available_encoders)
        .clone()
}

/// Fresh settings for `id`, for when the user switches encoder.
#[tauri::command]
pub fn encoder_defaults(id: EncoderId) -> VideoEncoderSettings {
    id.defaults()
}

/// The frame rates the menu lists first.
#[tauri::command]
pub fn common_frame_rates() -> Vec<FrameRate> {
    COMMON_FRAME_RATES.to_vec()
}
