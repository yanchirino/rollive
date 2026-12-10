use std::time::Duration;

use serde::{Deserialize, Serialize};

const NANOS_PER_SECOND: u128 = 1_000_000_000;
const NTSC_DEN: u32 = 1001;

/// Frames per second as an exact fraction, e.g. 30000/1001 for 29.97.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FrameRate {
    pub num: u32,
    pub den: u32,
}

/// The rates the frame-rate menu lists first.
pub const COMMON_FRAME_RATES: [FrameRate; 10] = [
    FrameRate::new(10, 1),
    FrameRate::new(20, 1),
    FrameRate::new(24_000, NTSC_DEN),
    FrameRate::new(25, 1),
    FrameRate::new(30_000, NTSC_DEN),
    FrameRate::new(30, 1),
    FrameRate::new(48, 1),
    FrameRate::new(50, 1),
    FrameRate::new(60_000, NTSC_DEN),
    FrameRate::new(60, 1),
];

impl Default for FrameRate {
    fn default() -> Self {
        Self::new(30, 1)
    }
}

impl FrameRate {
    pub const fn new(num: u32, den: u32) -> Self {
        Self { num, den }
    }

    /// Zero parts are read as 1 so a broken file never divides by zero.
    #[must_use]
    pub const fn sanitized(self) -> Self {
        Self {
            num: if self.num == 0 { 1 } else { self.num },
            den: if self.den == 0 { 1 } else { self.den },
        }
    }

    pub fn as_f64(self) -> f64 {
        let rate = self.sanitized();
        f64::from(rate.num) / f64::from(rate.den)
    }

    /// When frame `index` starts, counted exactly so long runs never drift.
    pub fn frame_start(self, index: u64) -> Duration {
        let rate = self.sanitized();
        let nanos =
            u128::from(index) * u128::from(rate.den) * NANOS_PER_SECOND / u128::from(rate.num);
        Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
    }

    /// Frames shown during `elapsed`, rounded down.
    pub fn frames_in(self, elapsed: Duration) -> u64 {
        let rate = self.sanitized();
        let frames =
            elapsed.as_nanos() * u128::from(rate.num) / (u128::from(rate.den) * NANOS_PER_SECOND);
        u64::try_from(frames).unwrap_or(u64::MAX)
    }

    /// Whole frames per second rounded up, for code that needs an integer rate.
    pub fn ceil(self) -> u32 {
        let rate = self.sanitized();
        rate.num.div_ceil(rate.den)
    }
}
