use serde::{Deserialize, Serialize};

use crate::alignment::Alignment;
use crate::bounds::Bounds;
use crate::crop::Crop;
use crate::legacy_layout::LegacyLayout;

/// Where an item sits on its scene's canvas and how its source is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Transform {
    /// Canvas point where the item's `pos_align` anchor sits; it also turns around it.
    pub x: f32,
    pub y: f32,
    /// Size of the box when `bounds` is not `None`.
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    /// Source pixels removed from each side before the item is laid out.
    pub crop: Crop,
    pub bounds: Bounds,
    pub pos_align: Alignment,
    pub bounds_align: Alignment,
    /// With Fill, Scale to width or Scale to height, cuts what overflows the box.
    pub crop_to_bounds: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    pub scale_x: f32,
    pub scale_y: f32,
    /// Items not drawn until their source's size lets their old layout convert.
    pub pending: Option<LegacyLayout>,
}

impl Transform {
    /// The whole `width`×`height` box from the top-left corner, fitting the source inside it.
    pub fn fill(width: f32, height: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width,
            height,
            rotation: 0.0,
            crop: Crop::default(),
            bounds: Bounds::Fit,
            pos_align: Alignment::TOP_LEFT,
            bounds_align: Alignment::CENTER,
            crop_to_bounds: false,
            flip_x: false,
            flip_y: false,
            scale_x: 1.0,
            scale_y: 1.0,
            pending: None,
        }
    }

    /// A new item: the source's own size at the canvas's top-left corner.
    pub fn native() -> Self {
        Self {
            bounds: Bounds::None,
            ..Self::fill(0.0, 0.0)
        }
    }
}
