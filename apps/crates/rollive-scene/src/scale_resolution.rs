use serde::{Deserialize, Serialize};

/// Output size of the scale filter.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ScaleResolution {
    /// Keeps the incoming size.
    #[default]
    None,
    /// The canvas base resolution.
    Base,
    /// Widens or heightens the source to `width:height`.
    Aspect {
        width: u32,
        height: u32,
    },
    Size {
        width: u32,
        height: u32,
    },
}
