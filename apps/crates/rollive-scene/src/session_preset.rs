use serde::{Deserialize, Serialize};

/// `AVCaptureSession` presets a camera may accept; the device picks the mode behind each one.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SessionPreset {
    Low,
    Medium,
    #[default]
    High,
    #[serde(rename = "320x240")]
    Res320x240,
    #[serde(rename = "352x288")]
    Res352x288,
    #[serde(rename = "640x480")]
    Res640x480,
    #[serde(rename = "960x540")]
    Res960x540,
    #[serde(rename = "1280x720")]
    Res1280x720,
    #[serde(rename = "1920x1080")]
    Res1920x1080,
    #[serde(rename = "3840x2160")]
    Res3840x2160,
}

impl SessionPreset {
    pub const ALL: [Self; 10] = [
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Res3840x2160,
        Self::Res1920x1080,
        Self::Res1280x720,
        Self::Res960x540,
        Self::Res640x480,
        Self::Res352x288,
        Self::Res320x240,
    ];
}
