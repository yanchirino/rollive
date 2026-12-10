use serde::{Deserialize, Serialize};

use crate::align::Align;

/// One of the nine anchor points of a rectangle.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Alignment {
    pub x: Align,
    pub y: Align,
}

impl Alignment {
    pub const TOP_LEFT: Self = Self {
        x: Align::Start,
        y: Align::Start,
    };
    pub const CENTER: Self = Self {
        x: Align::Center,
        y: Align::Center,
    };
}
