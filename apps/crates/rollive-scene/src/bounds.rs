use serde::{Deserialize, Serialize};

/// How a source fills its item. `None` sizes the item by scale; the
/// rest place the source inside the item's box. Fit is what items saved before `None` existed
/// used, so it stays the value assumed when the field is missing.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Bounds {
    /// No box: the item is the source's size times its scale.
    None,
    /// Whole picture inside the box, keeping its proportions.
    #[default]
    Fit,
    /// Box covered, keeping proportions; what overflows is cut.
    Fill,
    /// Picture deformed to the box.
    Stretch,
    /// Box width filled, height following the proportions.
    ScaleToWidth,
    /// Box height filled, width following the proportions.
    ScaleToHeight,
    /// Like Fit, but never enlarged past the source's own size.
    MaxSize,
}
