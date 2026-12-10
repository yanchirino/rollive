use serde::{Deserialize, Serialize};

use super::plane_shape::PlaneShape;

/// Pixel layout handed to the encoder.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ColorFormat {
    #[default]
    Nv12,
    I420,
    I444,
    P010,
    I010,
    P216,
    P416,
    /// Packed BGRA.
    Rgb,
}

impl ColorFormat {
    /// Formats above 8 bits per sample, which need the 16-bit canvas.
    pub const fn is_high_precision(self) -> bool {
        self.bit_depth() > 8
    }

    /// Significant bits per sample.
    pub const fn bit_depth(self) -> u32 {
        match self {
            Self::Nv12 | Self::I420 | Self::I444 | Self::Rgb => 8,
            Self::P010 | Self::I010 => 10,
            Self::P216 | Self::P416 => 16,
        }
    }

    /// Chroma subsampling as horizontal and vertical divisors.
    pub const fn subsampling(self) -> (u32, u32) {
        match self {
            Self::Nv12 | Self::I420 | Self::P010 | Self::I010 => (2, 2),
            Self::P216 => (2, 1),
            Self::I444 | Self::P416 | Self::Rgb => (1, 1),
        }
    }

    /// The planes of a `width`×`height` picture, luma first.
    pub fn planes(self, width: u32, height: u32) -> Vec<PlaneShape> {
        let (sx, sy) = self.subsampling();
        let (cw, ch) = (width.div_ceil(sx), height.div_ceil(sy));
        let bytes = if self.is_high_precision() { 2 } else { 1 };
        let plane = |width, height, channels| PlaneShape {
            width,
            height,
            channels,
            bytes_per_channel: bytes,
        };
        match self {
            Self::Rgb => vec![plane(width, height, 4)],
            Self::Nv12 | Self::P010 | Self::P216 | Self::P416 => {
                vec![plane(width, height, 1), plane(cw, ch, 2)]
            }
            Self::I420 | Self::I444 | Self::I010 => {
                vec![plane(width, height, 1), plane(cw, ch, 1), plane(cw, ch, 1)]
            }
        }
    }
}
