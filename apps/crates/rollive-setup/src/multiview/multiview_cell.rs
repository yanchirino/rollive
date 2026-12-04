use serde::{Deserialize, Serialize};

use super::multiview_tile::MultiviewTile;

/// One cell, as fractions of the multiview's width and height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MultiviewCell {
    pub tile: MultiviewTile,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
