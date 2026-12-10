use serde::{Deserialize, Serialize};

use super::downscale_filter::DownscaleFilter;
use super::frame_rate::FrameRate;
use crate::color::ColorSettings;

/// Base (canvas) and output resolution are free; the output may be larger than the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct VideoSettings {
    pub base_width: u32,
    pub base_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub frame_rate: FrameRate,
    pub scale_filter: DownscaleFilter,
    pub color: ColorSettings,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            base_width: 1920,
            base_height: 1080,
            output_width: 1920,
            output_height: 1080,
            frame_rate: FrameRate::default(),
            scale_filter: DownscaleFilter::default(),
            color: ColorSettings::default(),
        }
    }
}

impl VideoSettings {
    pub fn frame_rate(&self) -> FrameRate {
        self.frame_rate.sanitized()
    }

    pub fn base(&self) -> (u32, u32) {
        (self.base_width, self.base_height)
    }

    pub fn output(&self) -> (u32, u32) {
        (self.output_width, self.output_height)
    }
}
