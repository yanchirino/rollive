use rollive_broadcast::LiveStatus;
use rollive_setup::Platform;
use serde::Serialize;

/// One streamed platform and what its API reports about the stream.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PlatformLive {
    pub platform: Platform,
    pub status: LiveStatus,
}
