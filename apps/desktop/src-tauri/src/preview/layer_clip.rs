use serde::Deserialize;

/// The visible part of a layer, in CSS pixels, when its container shows only part of it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LayerClip {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
