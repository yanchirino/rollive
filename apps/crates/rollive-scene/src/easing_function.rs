use std::f32::consts::{FRAC_PI_2, PI};

use serde::{Deserialize, Serialize};

const ELASTIC_PERIOD: f32 = 13.0 * FRAC_PI_2;
const EXPONENT: f32 = 10.0;

/// The shape of an easing curve.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EasingFunction {
    Quadratic,
    #[default]
    Cubic,
    Quartic,
    Quintic,
    Sine,
    Circular,
    Exponential,
    Elastic,
    Bounce,
    Back,
}

impl EasingFunction {
    /// The ease-in curve; ease-out and ease-in-out mirror it.
    pub fn ease_in(self, t: f32) -> f32 {
        match self {
            Self::Quadratic => t.powi(2),
            Self::Cubic => t.powi(3),
            Self::Quartic => t.powi(4),
            Self::Quintic => t.powi(5),
            Self::Sine => 1.0 - (t * FRAC_PI_2).cos(),
            Self::Circular => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
            Self::Exponential if t <= 0.0 => 0.0,
            Self::Exponential => 2f32.powf(EXPONENT * (t - 1.0)),
            Self::Elastic => (ELASTIC_PERIOD * t).sin() * 2f32.powf(EXPONENT * (t - 1.0)),
            Self::Bounce => 1.0 - bounce_out(1.0 - t),
            Self::Back => t.powi(3) - t * (t * PI).sin(),
        }
    }
}

fn bounce_out(t: f32) -> f32 {
    if t < 4.0 / 11.0 {
        121.0 * t * t / 16.0
    } else if t < 8.0 / 11.0 {
        363.0 / 40.0 * t * t - 99.0 / 10.0 * t + 17.0 / 5.0
    } else if t < 9.0 / 10.0 {
        4356.0 / 361.0 * t * t - 35442.0 / 1805.0 * t + 16061.0 / 1805.0
    } else {
        54.0 / 5.0 * t * t - 513.0 / 25.0 * t + 268.0 / 25.0
    }
}
