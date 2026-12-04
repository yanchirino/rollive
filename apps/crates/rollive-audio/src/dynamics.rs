use crate::decibels::{db_to_amplitude, level_db};
use crate::envelope::Envelope;

/// Deepest cut an expander or gate applies.
const FLOOR_DB: f32 = -90.0;

/// How level above or below the threshold turns into gain.
#[derive(Debug, Clone, Copy)]
pub enum Curve {
    /// Above the threshold, level rises `1 / ratio` as fast; an infinite ratio is a limiter.
    Compress { threshold_db: f32, ratio: f32 },
    /// Below the threshold, level falls `ratio` times as fast; a large ratio is a gate.
    Expand { threshold_db: f32, ratio: f32 },
}

impl Curve {
    pub fn gain_db(self, level_db: f32) -> f32 {
        match self {
            Self::Compress {
                threshold_db,
                ratio,
            } => -(level_db - threshold_db).max(0.0) * (1.0 - 1.0 / ratio.max(1.0)),
            Self::Expand {
                threshold_db,
                ratio,
            } => (-(threshold_db - level_db).max(0.0) * (ratio.max(1.0) - 1.0)).max(FLOOR_DB),
        }
    }
}

/// Stereo-linked gain riding: one envelope on the louder channel drives both.
#[derive(Debug, Clone)]
pub struct Dynamics {
    envelope: Envelope,
    curve: Curve,
    makeup_db: f32,
}

impl Dynamics {
    pub fn new(curve: Curve, attack_ms: f32, release_ms: f32, makeup_db: f32, rate: u32) -> Self {
        Self {
            envelope: Envelope::new(attack_ms, release_ms, rate),
            curve,
            makeup_db,
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        let key = stereo.to_vec();
        self.process_keyed(stereo, &key);
    }

    /// Rides `stereo` with the level of `key` (a sidechain); missing key frames count as silence.
    pub fn process_keyed(&mut self, stereo: &mut [f32], key: &[f32]) {
        let keys = key.as_chunks::<2>().0;
        for (index, frame) in stereo.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let [left, right] = keys.get(index).copied().unwrap_or_default();
            let level = self.envelope.follow(left.abs().max(right.abs()));
            let gain = db_to_amplitude(self.curve.gain_db(level_db(level)) + self.makeup_db);
            frame[0] *= gain;
            frame[1] *= gain;
        }
    }
}
