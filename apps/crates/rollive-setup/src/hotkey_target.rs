use rollive_scene::{SceneId, SceneItemId, SourceId};
use serde::{Deserialize, Serialize};

use crate::frontend_action::FrontendAction;
use crate::item_hotkey::ItemHotkey;
use crate::quick_transition_id::QuickTransitionId;
use crate::source_hotkey::SourceHotkey;

/// What a hotkey acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum HotkeyTarget {
    Frontend {
        action: FrontendAction,
    },
    /// Puts the scene on air, or in the preview in studio mode.
    Scene {
        scene: SceneId,
    },
    Source {
        source: SourceId,
        action: SourceHotkey,
    },
    Item {
        scene: SceneId,
        item: SceneItemId,
        action: ItemHotkey,
    },
    QuickTransition {
        quick: QuickTransitionId,
    },
}
