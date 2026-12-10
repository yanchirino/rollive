use serde::{Deserialize, Serialize};

use crate::move_path::MovePath;
use crate::move_position::MovePosition;

pub const ZOOM_PERCENT_RANGE: std::ops::RangeInclusive<u32> = 0..=200;
const NO_ZOOM: u32 = 0;

/// How items only in one of the two scenes come in or go out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MoveSide {
    pub path: MovePath,
    pub position: MovePosition,
    /// Within `ZOOM_PERCENT_RANGE`: the item's scale away from its place, relative to it.
    pub zoom: u32,
    pub fade: bool,
}

impl MoveSide {
    pub fn appearing() -> Self {
        Self::from(MovePosition::Left)
    }

    pub fn disappearing() -> Self {
        Self::from(MovePosition::Right)
    }

    /// The zoom as a scale factor.
    #[allow(clippy::cast_precision_loss, reason = "at most 200")]
    pub fn zoom_factor(&self) -> f32 {
        let max = *ZOOM_PERCENT_RANGE.end();
        self.zoom.min(max) as f32 / 100.0
    }
}

impl From<MovePosition> for MoveSide {
    fn from(position: MovePosition) -> Self {
        Self {
            path: MovePath::default(),
            position,
            zoom: NO_ZOOM,
            fade: false,
        }
    }
}
