use rollive_scene::{FilterKind, SourceId, SuppressionMethod};

use crate::bass_boost::{BassBoost, Squash};
use crate::biquad::Biquad;
use crate::dynamics::{Curve, Dynamics};
use crate::exciter::Exciter;
use crate::expander::{Expander, ExpanderSettings, Mode};
use crate::fader::fader_to_db;
use crate::gain::apply_gain;
use crate::noise_gate::NoiseGate;
use crate::noise_suppressor::NoiseSuppressor;
use crate::speex_suppressor::SpeexSuppressor;
use crate::three_band_eq::ThreeBandEq;

/// Another source's raw audio for this tick, looked up by a sidechain compressor.
pub type Sidechains<'a> = &'a [(SourceId, Vec<f32>)];

/// The running processor of one audio filter, holding its state between blocks.
#[derive(Debug)]
pub enum AudioFilter {
    Gain(f32),
    Polarity,
    Biquad(Biquad),
    Eq(Box<ThreeBandEq>),
    Gate(NoiseGate),
    Dynamics(Dynamics),
    Sidechain(Dynamics, SourceId),
    Expander(Box<Expander>),
    Exciter(Exciter),
    BassBoost(BassBoost),
    RnNoise(Box<NoiseSuppressor>),
    Speex(Box<SpeexSuppressor>),
    Monitor { db: f32, tap: Vec<f32> },
}

impl AudioFilter {
    /// `None` for video filters.
    #[allow(clippy::too_many_lines, reason = "one arm per audio filter kind")]
    pub fn new(kind: &FilterKind, rate: u32) -> Option<Self> {
        Some(match *kind {
            FilterKind::Gain { db } => Self::Gain(db),
            FilterKind::Polarity => Self::Polarity,
            FilterKind::NoiseSuppression {
                method,
                suppress_level_db,
                ..
            } => match method {
                SuppressionMethod::Speex => {
                    Self::Speex(Box::new(SpeexSuppressor::new(suppress_level_db, rate)))
                }
                SuppressionMethod::RnNoise | SuppressionMethod::Nvidia => {
                    Self::RnNoise(Box::default())
                }
            },
            FilterKind::HighPass { frequency } => Self::Biquad(Biquad::high_pass(frequency, rate)),
            FilterKind::Equalizer {
                low_db,
                mid_db,
                high_db,
            } => Self::Eq(Box::new(ThreeBandEq::new(low_db, mid_db, high_db, rate))),
            FilterKind::NoiseGate {
                open_threshold_db,
                close_threshold_db,
                attack_ms,
                hold_ms,
                release_ms,
            } => Self::Gate(NoiseGate::new(
                open_threshold_db,
                close_threshold_db,
                attack_ms,
                hold_ms,
                release_ms,
                rate,
            )),
            FilterKind::Compressor {
                ratio,
                threshold_db,
                attack_ms,
                release_ms,
                output_gain_db,
                sidechain,
            } => {
                let curve = Curve::Compress {
                    threshold_db,
                    ratio,
                };
                let dynamics = Dynamics::new(curve, attack_ms, release_ms, output_gain_db, rate);
                match sidechain {
                    Some(source) => Self::Sidechain(dynamics, source),
                    None => Self::Dynamics(dynamics),
                }
            }
            FilterKind::Expander {
                ratio,
                threshold_db,
                attack_ms,
                release_ms,
                output_gain_db,
                detector,
                ..
            } => Self::Expander(Box::new(Expander::new(
                &ExpanderSettings {
                    mode: Mode::Expand,
                    detector,
                    ratio,
                    threshold_db,
                    attack_ms,
                    release_ms,
                    output_gain_db,
                },
                rate,
            ))),
            FilterKind::UpwardCompressor {
                ratio,
                threshold_db,
                attack_ms,
                release_ms,
                output_gain_db,
                knee_db,
                detector,
            } => Self::Expander(Box::new(Expander::new(
                &ExpanderSettings {
                    mode: Mode::UpwardCompress { knee_db },
                    detector,
                    ratio,
                    threshold_db,
                    attack_ms,
                    release_ms,
                    output_gain_db,
                },
                rate,
            ))),
            FilterKind::Limiter {
                threshold_db,
                release_ms,
            } => Self::Dynamics(Dynamics::new(
                Curve::Compress {
                    threshold_db,
                    ratio: f32::INFINITY,
                },
                0.0,
                release_ms,
                0.0,
                rate,
            )),
            FilterKind::Exciter { frequency, amount } => {
                Self::Exciter(Exciter::new(frequency, amount, rate))
            }
            FilterKind::BassBoost {
                frequency,
                amount,
                threshold_db,
                ratio,
                attack_ms,
                release_ms,
                makeup_db,
            } => Self::BassBoost(BassBoost::new(
                frequency,
                amount,
                Squash {
                    threshold_db,
                    ratio,
                    attack_ms,
                    release_ms,
                    makeup_db,
                },
                rate,
            )),
            FilterKind::Monitor { volume, .. } => Self::Monitor {
                db: fader_to_db(volume / FilterKind::MONITOR_MAX_VOLUME),
                tap: Vec::new(),
            },
            FilterKind::ColorCorrection { .. }
            | FilterKind::ChromaKey { .. }
            | FilterKind::Lut { .. }
            | FilterKind::CropPad { .. }
            | FilterKind::Sharpen { .. }
            | FilterKind::ColorKey { .. }
            | FilterKind::LumaKey { .. }
            | FilterKind::ImageMask { .. }
            | FilterKind::Scroll { .. }
            | FilterKind::Scale { .. }
            | FilterKind::RenderDelay { .. }
            | FilterKind::AsyncDelay { .. }
            | FilterKind::HdrTonemap { .. }
            | FilterKind::SdrOnHdr { .. }
            | FilterKind::BackgroundRemoval { .. }
            | FilterKind::Blur { .. }
            | FilterKind::BackgroundBlur { .. }
            | FilterKind::Extension(_) => return None,
        })
    }

    pub fn process(&mut self, stereo: &mut [f32], sidechains: Sidechains) {
        match self {
            Self::Gain(db) => apply_gain(stereo, *db, false),
            Self::Polarity => stereo.iter_mut().for_each(|s| *s = -*s),
            Self::Biquad(filter) => filter.process(stereo),
            Self::Eq(eq) => eq.process(stereo),
            Self::Gate(gate) => gate.process(stereo),
            Self::Dynamics(dynamics) => dynamics.process(stereo),
            Self::Sidechain(dynamics, source) => {
                let key = sidechains.iter().find(|(id, _)| id == source);
                dynamics.process_keyed(stereo, key.map_or(&[][..], |(_, key)| key));
            }
            Self::Expander(expander) => expander.process(stereo),
            Self::Exciter(exciter) => exciter.process(stereo),
            Self::BassBoost(boost) => boost.process(stereo),
            Self::RnNoise(suppressor) => suppressor.process(stereo),
            Self::Speex(suppressor) => suppressor.process(stereo),
            Self::Monitor { db, tap } => {
                tap.clear();
                tap.extend_from_slice(stereo);
                apply_gain(tap, *db, false);
            }
        }
    }

    /// What a monitor filter copied in the last block.
    pub fn tap(&self) -> Option<&[f32]> {
        match self {
            Self::Monitor { tap, .. } => Some(tap),
            _ => None,
        }
    }
}
