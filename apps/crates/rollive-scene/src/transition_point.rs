use serde::{Deserialize, Serialize};

const TRANSITION_POINT_MAX: u32 = 120_000;
const MIN_FRACTION: f32 = 0.001;
const MAX_FRACTION: f32 = 0.999;
const NS_PER_MS: f64 = 1_000_000.0;

/// When a stinger swaps the scenes, counted in clip time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "unit", content = "value", rename_all = "camelCase")]
pub enum TransitionPoint {
    Ms(u32),
    Frame(u32),
}

impl Default for TransitionPoint {
    fn default() -> Self {
        Self::Ms(0)
    }
}

impl TransitionPoint {
    /// The point as a fraction of the stinger, kept off both ends so each scene shows a moment.
    #[allow(
        clippy::cast_precision_loss,
        reason = "clip lengths and frame counts are small"
    )]
    #[allow(clippy::cast_possible_truncation, reason = "a fraction in 0..1")]
    pub fn fraction(self, duration_ns: u64, frames: u64) -> f32 {
        let fraction = match self {
            Self::Ms(ms) => {
                f64::from(ms.min(TRANSITION_POINT_MAX)) * NS_PER_MS / duration_ns as f64
            }
            Self::Frame(frame) => f64::from(frame.min(TRANSITION_POINT_MAX)) / frames as f64,
        };
        if fraction.is_nan() {
            return MIN_FRACTION;
        }
        (fraction as f32).clamp(MIN_FRACTION, MAX_FRACTION)
    }
}
