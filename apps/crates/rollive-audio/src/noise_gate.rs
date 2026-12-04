use rollive_media::units::MS_PER_SECOND;

use crate::decibels::db_to_amplitude;

/// The level detector falls from the open to the close threshold in this long.
const DECAY_SECONDS: f32 = 1.0 / 75.0;

/// Hysteresis gate: opens when the louder channel passes the open threshold, closes once the
/// decaying level drops under the close threshold and the hold time has run out. Gain moves
/// linearly over the attack and release times.
#[derive(Debug, Clone)]
pub struct NoiseGate {
    open: f32,
    close: f32,
    attack_step: f32,
    release_step: f32,
    decay_step: f32,
    hold: f32,
    sample_time: f32,
    is_open: bool,
    level: f32,
    gain: f32,
    held: f32,
}

impl NoiseGate {
    #[allow(
        clippy::cast_precision_loss,
        reason = "sample rates are far below 2^24"
    )]
    pub fn new(
        open_db: f32,
        close_db: f32,
        attack_ms: f32,
        hold_ms: f32,
        release_ms: f32,
        rate: u32,
    ) -> Self {
        let rate = rate as f32;
        let ms_per_second = MS_PER_SECOND as f32;
        let (open, close) = (db_to_amplitude(open_db), db_to_amplitude(close_db));
        let per_sample = |ms: f32| 1.0 / (ms.max(1.0) / ms_per_second * rate);
        Self {
            open,
            close,
            attack_step: per_sample(attack_ms),
            release_step: per_sample(release_ms),
            decay_step: (open - close) / (DECAY_SECONDS * rate),
            hold: hold_ms / ms_per_second,
            sample_time: 1.0 / rate,
            is_open: false,
            level: 0.0,
            gain: 0.0,
            held: 0.0,
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        for frame in stereo.as_chunks_mut::<2>().0 {
            let current = frame[0].abs().max(frame[1].abs());
            if current > self.open && !self.is_open {
                self.is_open = true;
            }
            if self.level < self.close && self.is_open {
                self.held = 0.0;
                self.is_open = false;
            }
            self.level = self.level.max(current) - self.decay_step;
            if self.is_open {
                self.gain = (self.gain + self.attack_step).min(1.0);
            } else {
                self.held += self.sample_time;
                if self.held > self.hold {
                    self.gain = (self.gain - self.release_step).max(0.0);
                }
            }
            frame[0] *= self.gain;
            frame[1] *= self.gain;
        }
    }
}
