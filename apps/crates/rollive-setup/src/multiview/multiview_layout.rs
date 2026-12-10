use serde::{Deserialize, Serialize};

/// How the multiview arranges the preview, the program and the scenes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MultiviewLayout {
    /// Preview and program on top, eight scenes below.
    #[default]
    HorizontalTop8,
    HorizontalBottom8,
    /// Preview and program stacked on the left, eight scenes on the right.
    VerticalLeft8,
    VerticalRight8,
    HorizontalTop18,
    HorizontalTop24,
    ScenesOnly4,
    ScenesOnly9,
    ScenesOnly16,
    ScenesOnly25,
}

impl MultiviewLayout {
    /// How many scenes it shows.
    pub fn scenes(self) -> usize {
        match self {
            Self::HorizontalTop8
            | Self::HorizontalBottom8
            | Self::VerticalLeft8
            | Self::VerticalRight8 => 8,
            Self::HorizontalTop18 => 18,
            Self::HorizontalTop24 => 24,
            Self::ScenesOnly4 => 4,
            Self::ScenesOnly9 => 9,
            Self::ScenesOnly16 => 16,
            Self::ScenesOnly25 => 25,
        }
    }

    pub fn scenes_only(self) -> bool {
        matches!(
            self,
            Self::ScenesOnly4 | Self::ScenesOnly9 | Self::ScenesOnly16 | Self::ScenesOnly25
        )
    }
}
