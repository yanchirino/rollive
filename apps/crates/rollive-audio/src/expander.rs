use rollive_scene::Detector;

use crate::decibels::{amplitude_to_db, coefficient, db_to_amplitude};

const FLOOR_DB: f32 = -60.0;
/// Detector floor; keeps an upward compressor from boosting digital silence without bound.
const MIN_LEVEL_DB: f32 = -96.0;
/// The RMS detector averages over roughly the last 10 ms.
const RMS_WINDOW_SAMPLES_PER_SECOND: f32 = 100.0;

/// Whether level under the threshold is pushed down or pulled up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Expand,
    /// Soft over the given knee width in dB.
    UpwardCompress {
        knee_db: f32,
    },
}

/// Per-channel expander or upward compressor. Gain is computed and smoothed in dB.
#[derive(Debug, Clone)]
pub struct Expander {
    mode: Mode,
    detector: Detector,
    threshold_db: f32,
    slope: f32,
    output_gain: f32,
    attack: f32,
    release: f32,
    rms_coefficient: f32,
    rms: [f32; 2],
    gain_db: [f32; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct ExpanderSettings {
    pub mode: Mode,
    pub detector: Detector,
    pub ratio: f32,
    pub threshold_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub output_gain_db: f32,
}

impl Expander {
    #[allow(
        clippy::cast_precision_loss,
        reason = "sample rates are far below 2^24"
    )]
    pub fn new(settings: &ExpanderSettings, rate: u32) -> Self {
        Self {
            mode: settings.mode,
            detector: settings.detector,
            threshold_db: settings.threshold_db,
            slope: 1.0 - settings.ratio,
            output_gain: db_to_amplitude(settings.output_gain_db),
            attack: coefficient(settings.attack_ms.max(1.0), rate),
            release: coefficient(settings.release_ms.max(1.0), rate),
            rms_coefficient: (-RMS_WINDOW_SAMPLES_PER_SECOND / rate as f32).exp2(),
            rms: [0.0; 2],
            gain_db: [0.0; 2],
        }
    }

    fn target_db(&self, level_db: f32) -> f32 {
        let under = self.threshold_db - level_db;
        match self.mode {
            Mode::Expand if under > 0.0 => (self.slope * under).max(FLOOR_DB),
            Mode::Expand => 0.0,
            Mode::UpwardCompress { knee_db } => {
                let half = knee_db / 2.0;
                if under <= -half {
                    0.0
                } else if under < half && knee_db > 0.0 {
                    self.slope * (under + half).powi(2) / (2.0 * knee_db)
                } else {
                    self.slope * under
                }
            }
        }
    }

    pub fn process(&mut self, stereo: &mut [f32]) {
        for frame in stereo.as_chunks_mut::<2>().0 {
            for (channel, sample) in frame.iter_mut().enumerate() {
                let envelope = match self.detector {
                    Detector::Rms => {
                        let mean = &mut self.rms[channel];
                        *mean = self.rms_coefficient * *mean
                            + (1.0 - self.rms_coefficient) * *sample * *sample;
                        mean.max(0.0).sqrt()
                    }
                    Detector::Peak => sample.abs(),
                };
                let target = self.target_db(amplitude_to_db(envelope).max(MIN_LEVEL_DB));
                let previous = self.gain_db[channel];
                let smoothing = if target > previous {
                    self.attack
                } else {
                    self.release
                };
                let gain_db = smoothing * previous + (1.0 - smoothing) * target;
                self.gain_db[channel] = gain_db;
                let gain_db = if self.mode == Mode::Expand {
                    gain_db.min(0.0)
                } else {
                    gain_db
                };
                *sample *= db_to_amplitude(gain_db) * self.output_gain;
            }
        }
    }
}
