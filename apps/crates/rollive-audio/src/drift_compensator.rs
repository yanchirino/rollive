use rollive_media::units::MS_PER_SECOND;

/// Fill a monitor device keeps just before each push: rides out tick jitter without lagging the
/// room audibly.
const TARGET_MS: f64 = 30.0;
/// Drift that starts a correction; less is jitter, and chasing it would wobble the pitch.
const TOLERANCE_MS: f64 = 5.0;
const SETTLED_MS: f64 = 1.0;
const AVERAGE_WEIGHT: f64 = 0.05;
const CONVERGE_BLOCKS: f64 = 50.0;
/// Largest stretch as a fraction of a block, far below an audible pitch change.
const MAX_STRETCH: f64 = 0.005;
#[allow(clippy::cast_precision_loss, reason = "a thousand")]
const MS_PER_SECOND_F64: f64 = MS_PER_SECOND as f64;

/// Keeps a playback device whose clock drifts from the engine's at a steady fill, so its latency
/// neither grows into overflow nor shrinks into dropouts.
#[derive(Debug, Default, Clone, Copy)]
pub struct DriftCompensator {
    average: Option<f64>,
    correcting: bool,
}

impl DriftCompensator {
    /// Frames to add (drop when negative) while producing the next `frames` frames for a device at
    /// `rate` that still has `queued` frames to play.
    pub fn delta(&mut self, queued: usize, frames: usize, rate: u32) -> i32 {
        #[allow(
            clippy::cast_precision_loss,
            reason = "a device buffer holds a few seconds"
        )]
        let (queued, frames) = (queued as f64, frames as f64);
        let average = self.average.map_or(queued, |average| {
            average + (queued - average) * AVERAGE_WEIGHT
        });
        self.average = Some(average);
        let span = |ms: f64| ms * f64::from(rate) / MS_PER_SECOND_F64;
        let error = span(TARGET_MS) - average;
        if error.abs() > span(TOLERANCE_MS) {
            self.correcting = true;
        } else if error.abs() < span(SETTLED_MS) {
            self.correcting = false;
        }
        if !self.correcting {
            return 0;
        }
        let limit = (frames * MAX_STRETCH).max(1.0);
        #[allow(clippy::cast_possible_truncation, reason = "clamped to a few frames")]
        let delta = (error / CONVERGE_BLOCKS).clamp(-limit, limit).round() as i32;
        delta
    }
}
