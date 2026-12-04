/// A window that can be captured; `id` is what a window source stores.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct WindowInfo {
    pub id: String,
    pub title: String,
    pub app: String,
}
