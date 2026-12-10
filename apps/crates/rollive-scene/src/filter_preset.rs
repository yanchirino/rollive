use serde::{Deserialize, Serialize};

use crate::filter_kind::FilterKind;
use crate::filter_type::FilterType;

/// A ready-made chain of filters added in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum FilterPreset {
    /// Broadcast voice: rumble cut, denoise, gate, heavy compression, tone, bass, exciter, ceiling.
    RadioVoice,
}

impl FilterPreset {
    pub fn filters(self) -> Vec<FilterKind> {
        match self {
            Self::RadioVoice => vec![
                FilterKind::neutral(FilterType::HighPass),
                FilterKind::neutral(FilterType::NoiseSuppression),
                radio_gate(),
                FilterKind::Compressor {
                    ratio: 4.0,
                    threshold_db: -24.0,
                    attack_ms: 5.0,
                    release_ms: 80.0,
                    output_gain_db: 8.0,
                    sidechain: None,
                },
                FilterKind::Equalizer {
                    low_db: 2.0,
                    mid_db: -1.0,
                    high_db: 2.0,
                },
                radio_bass(),
                FilterKind::Exciter {
                    frequency: 3500.0,
                    amount: 0.3,
                },
                FilterKind::Limiter {
                    threshold_db: -1.0,
                    release_ms: 50.0,
                },
            ],
        }
    }
}

fn radio_gate() -> FilterKind {
    let mut gate = FilterKind::neutral(FilterType::NoiseGate);
    if let FilterKind::NoiseGate {
        open_threshold_db,
        close_threshold_db,
        attack_ms,
        ..
    } = &mut gate
    {
        *open_threshold_db = -39.0;
        *close_threshold_db = -45.0;
        *attack_ms = 5.0;
    }
    gate
}

fn radio_bass() -> FilterKind {
    let mut bass = FilterKind::neutral(FilterType::BassBoost);
    if let FilterKind::BassBoost {
        frequency, amount, ..
    } = &mut bass
    {
        *frequency = 110.0;
        *amount = 0.35;
    }
    bass
}
