use serde::{Deserialize, Serialize};

/// Where a stinger's track matte comes from.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MatteLayout {
    /// The clip is twice as wide: the picture on the left, the matte on the right.
    #[default]
    Horizontal,
    /// The clip is twice as tall: the picture on top, the matte below.
    Vertical,
    /// The matte is another file played alongside.
    SeparateFile,
    /// Only the matte blends the scenes; the clip itself is not drawn.
    Mask,
}

impl MatteLayout {
    /// How many times wider and taller than the picture the clip is.
    pub fn factors(self) -> (u32, u32) {
        match self {
            Self::Horizontal => (2, 1),
            Self::Vertical => (1, 2),
            Self::SeparateFile | Self::Mask => (1, 1),
        }
    }
}
