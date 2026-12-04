use serde::{Deserialize, Serialize};

use crate::monitor_id::MonitorId;
use crate::window_geometry::WindowGeometry;

/// Full screen on a display, or a window of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", content = "at", rename_all = "camelCase")]
pub enum ProjectorPlacement {
    Monitor(MonitorId),
    Window(WindowGeometry),
}
