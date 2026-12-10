use serde::{Deserialize, Serialize};

use super::reconnect_settings::ReconnectSettings;
use super::stream_delay::StreamDelay;
use super::vod_track::VodTrack;
use crate::encoder::VideoEncoderSettings;

/// Encoder and network settings shared by every streaming destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct StreamSettings {
    pub encoder: VideoEncoderSettings,
    pub audio_kbps: u32,
    /// Buffered video (ms) after which a congested destination drops B-frames.
    pub drop_threshold_ms: u32,
    /// Buffered video (ms) after which it also drops P-frames.
    pub pframe_drop_threshold_ms: u32,
    pub reconnect: ReconnectSettings,
    pub delay: StreamDelay,
    pub vod: VodTrack,
    /// Lowers the encoder bitrate while a destination's queue grows instead of dropping frames.
    pub dynamic_bitrate: bool,
}

impl Default for StreamSettings {
    fn default() -> Self {
        Self {
            encoder: VideoEncoderSettings::default(),
            audio_kbps: 160,
            drop_threshold_ms: 700,
            pframe_drop_threshold_ms: 900,
            reconnect: ReconnectSettings::default(),
            delay: StreamDelay::default(),
            vod: VodTrack::default(),
            dynamic_bitrate: false,
        }
    }
}
