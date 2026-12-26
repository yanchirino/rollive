use serde::{Deserialize, Serialize};

/// A vertical scene belongs to the vertical canvas's own list. A group is a scene owned by the one
/// item that shows it; it never appears in a scene list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SceneKind {
    #[default]
    Scene,
    Vertical,
    Group,
}
