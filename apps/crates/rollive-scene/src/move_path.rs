use serde::{Deserialize, Serialize};

use crate::easing::Easing;

pub const CURVE_RANGE: std::ops::RangeInclusive<f32> = -2.0..=2.0;

/// How items travel during a move transition.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct MovePath {
    pub easing: Easing,
    /// Within `CURVE_RANGE`; 0 is a straight line, the sign picks the side the path bends to.
    pub curve: f32,
}
