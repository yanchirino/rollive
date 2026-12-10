use serde::{Deserialize, Serialize};

use crate::frontend_action::FrontendAction;
use crate::hotkey_target::HotkeyTarget;
use crate::key_combo::KeyCombo;

/// An action and every combination that runs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Hotkey {
    pub target: HotkeyTarget,
    #[serde(default)]
    pub bindings: Vec<KeyCombo>,
}

impl Hotkey {
    pub fn new(target: HotkeyTarget, keys: &str) -> Self {
        Self {
            target,
            bindings: vec![KeyCombo::new(keys)],
        }
    }

    pub fn frontend(action: FrontendAction, keys: &str) -> Self {
        Self::new(HotkeyTarget::Frontend { action }, keys)
    }
}

/// The shortcuts every new setup starts with; each pair shares one combination.
pub fn default_hotkeys() -> Vec<Hotkey> {
    [
        (FrontendAction::StartStreaming, "CmdOrCtrl+Shift+S"),
        (FrontendAction::StartRecording, "CmdOrCtrl+Shift+R"),
        (FrontendAction::PauseRecording, "CmdOrCtrl+Shift+P"),
        (FrontendAction::AddChapterMarker, "M"),
        (FrontendAction::SaveReplay, "CmdOrCtrl+Shift+B"),
        (FrontendAction::Transition, "Space"),
        (FrontendAction::EnableStudioMode, "CmdOrCtrl+Shift+E"),
    ]
    .into_iter()
    .flat_map(|(action, keys)| {
        std::iter::once(action)
            .chain(action.pair())
            .map(move |action| Hotkey::frontend(action, keys))
    })
    .collect()
}
