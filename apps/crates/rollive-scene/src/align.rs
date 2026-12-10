use serde::{Deserialize, Serialize};

/// Where a picture sits along one axis of its box when it does not fill it exactly.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

impl Align {
    /// Share of the leftover space placed before the picture.
    pub fn share(self) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => 0.5,
            Self::End => 1.0,
        }
    }
}
