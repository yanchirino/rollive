use serde::{Deserialize, Serialize};

/// The `2x` modes show each field as its own frame, doubling the frame rate.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum DeinterlaceMode {
    #[default]
    Disable,
    Discard,
    Retro,
    Blend,
    Blend2x,
    Linear,
    Linear2x,
    Yadif,
    Yadif2x,
}

impl DeinterlaceMode {
    pub fn doubles_rate(self) -> bool {
        matches!(
            self,
            Self::Retro | Self::Blend2x | Self::Linear2x | Self::Yadif2x
        )
    }
}
