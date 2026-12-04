/// A screen that can be captured; `id` is what a display source stores.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DisplayInfo {
    /// The display UUID.
    pub id: String,
    /// Localized name, empty when the system does not report one.
    pub name: String,
    /// Size in physical pixels.
    pub width: u32,
    pub height: u32,
    /// Origin in the desktop layout, in points.
    pub x: i32,
    pub y: i32,
}
