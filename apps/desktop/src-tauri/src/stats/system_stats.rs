use serde::Serialize;

/// Machine, render, encoder and disk numbers for the statistics window.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub system_cpu_percent: f32,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ram_mb: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ram_used_mb: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ram_total_mb: u64,
    pub fps: f32,
    pub render_ms: f32,
    pub readback_ms: f32,
    /// Frames the render produced and the ones it skipped for falling behind.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub rendered_frames: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub lagged_frames: u64,
    /// Frames handed to the encoders and the ones a busy encoder skipped.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub encoded_frames: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub skipped_frames: u64,
    /// Average bitrate of the running recording; 0 when not recording.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub recording_kbps: u64,
    /// Media time waiting in the recording's queue.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub recording_queue_ms: u64,
    /// The recording's queue filled and its encoders wait for the disk.
    pub slow_disk: bool,
    /// Bitrate the disk estimate uses: the running recording's, or the expected one.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub estimate_kbps: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub disk_free_bytes: u64,
    /// Time until the recordings disk is full at `estimate_kbps`.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub disk_seconds_left: Option<u64>,
}
