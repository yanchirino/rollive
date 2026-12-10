use serde::{Deserialize, Serialize};

/// What an item saved in an older format still needs its source's size to convert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LegacyLayout {
    /// `crop` is still in pixels of the item's box.
    pub crop_in_box: bool,
    /// The item has no box and turned around the centre of its picture, with `(x, y)` its
    /// top-left corner.
    pub rotated_around_center: bool,
}
