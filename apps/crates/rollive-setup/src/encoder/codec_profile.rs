use serde::{Deserialize, Serialize};

use super::hardware_codec::HardwareCodec;

/// H.264 or HEVC profile requested from a hardware encoder.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum CodecProfile {
    Baseline,
    Main,
    #[default]
    High,
    Main10,
}

impl CodecProfile {
    /// The profile each codec starts with.
    pub const fn for_codec(codec: HardwareCodec) -> Self {
        match codec {
            HardwareCodec::H264 => Self::High,
            HardwareCodec::Hevc => Self::Main,
        }
    }
}
