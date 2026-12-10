use serde::{Deserialize, Serialize};

use crate::matte_layout::MatteLayout;

/// A black-and-white picture that decides, pixel by pixel, which scene a stinger shows.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct TrackMatte {
    pub layout: MatteLayout,
    /// Only read with `MatteLayout::SeparateFile`.
    pub path: String,
    pub invert: bool,
}
