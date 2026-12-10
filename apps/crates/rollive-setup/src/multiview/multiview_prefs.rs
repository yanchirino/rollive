use serde::{Deserialize, Serialize};

use super::multiview_layout::MultiviewLayout;

/// Multiview options, kept per user rather than per setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct MultiviewPrefs {
    pub layout: MultiviewLayout,
    /// Scene names under each cell.
    pub labels: bool,
    /// Action- and title-safe margins over the preview and program.
    pub safe_area: bool,
    /// Clicking a scene cues it in the preview, double-clicking takes it.
    pub click_to_switch: bool,
}

impl Default for MultiviewPrefs {
    fn default() -> Self {
        Self {
            layout: MultiviewLayout::default(),
            labels: true,
            safe_area: true,
            click_to_switch: true,
        }
    }
}
