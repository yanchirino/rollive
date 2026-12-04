use rollive_scene::SourceId;
use serde::Serialize;

/// Meter reading of one source per stereo channel, sent to the mixer: post-fader peak and the
/// pre-fader input peak.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SourceLevel {
    pub source: SourceId,
    pub peak_db: [f32; 2],
    pub input_peak_db: [f32; 2],
}
