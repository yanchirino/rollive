/// One size and rate a camera offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CameraMode {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

/// The modes ordered from the most pixels down, faster first among equals, without repeats.
pub fn best_first(mut modes: Vec<CameraMode>) -> Vec<CameraMode> {
    modes.sort_by_key(|m| std::cmp::Reverse((u64::from(m.width) * u64::from(m.height), m.fps)));
    modes.dedup();
    modes
}
