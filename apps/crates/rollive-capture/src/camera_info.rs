/// A camera or capture card; `id` is what a camera source stores.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CameraInfo {
    pub id: String,
    pub name: String,
}
