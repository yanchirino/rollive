use rollive_scene::SDR_WHITE_NITS;
use serde::{Deserialize, Serialize};

use super::color_format::ColorFormat;
use super::color_range::ColorRange;
use super::color_space::ColorSpace;

/// How the program is converted for the encoders. Nits: SDR white 80…480, HDR peak 400…10000.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ColorSettings {
    pub format: ColorFormat,
    pub space: ColorSpace,
    pub range: ColorRange,
    pub sdr_white_nits: u32,
    pub hdr_peak_nits: u32,
}

impl Default for ColorSettings {
    fn default() -> Self {
        Self {
            format: ColorFormat::Nv12,
            space: ColorSpace::Bt709,
            range: ColorRange::Partial,
            sdr_white_nits: SDR_WHITE_NITS,
            hdr_peak_nits: 1000,
        }
    }
}

impl ColorSettings {
    /// The canvas renders with 16 bits per channel for high-precision formats and HDR spaces.
    pub const fn wide_canvas(&self) -> bool {
        self.format.is_high_precision() || self.space.is_hdr()
    }

    /// Limited-range NV12 or P010, the layouts hardware encoders read from GPU-shareable
    /// surfaces.
    pub const fn fits_surface(&self) -> bool {
        matches!(self.format, ColorFormat::Nv12 | ColorFormat::P010)
            && matches!(self.range, ColorRange::Partial)
    }
}
