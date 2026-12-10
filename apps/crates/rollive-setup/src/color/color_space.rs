use serde::{Deserialize, Serialize};

/// Matrix, primaries and transfer the encoded picture declares.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ColorSpace {
    Bt601,
    #[default]
    Bt709,
    Srgb,
    Bt2100Pq,
    Bt2100Hlg,
}

impl ColorSpace {
    pub const fn is_hdr(self) -> bool {
        matches!(self, Self::Bt2100Pq | Self::Bt2100Hlg)
    }

    /// Luma weights of red and blue (`Kr`, `Kb`) of the space's YUV matrix.
    pub const fn luma_weights(self) -> (f64, f64) {
        match self {
            Self::Bt601 => (0.299, 0.114),
            Self::Bt709 | Self::Srgb => (0.2126, 0.0722),
            Self::Bt2100Pq | Self::Bt2100Hlg => (0.2627, 0.0593),
        }
    }
}
