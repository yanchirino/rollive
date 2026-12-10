use serde::{Deserialize, Serialize};

/// Where an item that is only in one scene comes from or goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MovePosition {
    InPlace,
    Center,
    /// Off the canvas along the line from the canvas's centre through the item's.
    AwayFromCenter,
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}
