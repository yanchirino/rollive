use rollive_media::units::MICROS_PER_MS;

const PFRAME_MARGIN_MS: u32 = 200;

/// How much buffered video a congested destination tolerates before dropping B-frames, and then
/// P-frames, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DropThresholds {
    pub bframes_ms: u32,
    pub pframes_ms: u32,
}

impl Default for DropThresholds {
    fn default() -> Self {
        Self {
            bframes_ms: 700,
            pframes_ms: 900,
        }
    }
}

impl DropThresholds {
    pub(crate) fn bframes_us(self) -> i64 {
        i64::from(self.bframes_ms) * MICROS_PER_MS
    }

    /// P-frames are dropped no sooner than 200 ms after B-frames would be.
    pub(crate) fn pframes_us(self) -> i64 {
        i64::from(self.pframes_ms.max(self.bframes_ms + PFRAME_MARGIN_MS)) * MICROS_PER_MS
    }
}
