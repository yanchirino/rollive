use serde::{Deserialize, Serialize};

use crate::key_action::KeyAction;
use crate::key_modifiers::KeyModifiers;
use crate::mouse_button::MouseButton;

/// Mouse and keyboard input for a browser source's page, in page pixels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BrowserEvent {
    MouseMove {
        x: i32,
        y: i32,
        /// The pointer left the page.
        leave: bool,
        modifiers: KeyModifiers,
    },
    MouseButton {
        x: i32,
        y: i32,
        button: MouseButton,
        up: bool,
        clicks: u32,
        modifiers: KeyModifiers,
    },
    MouseWheel {
        x: i32,
        y: i32,
        delta_x: i32,
        delta_y: i32,
        modifiers: KeyModifiers,
    },
    Key {
        action: KeyAction,
        /// Windows virtual-key code, which pages read as `keyCode`.
        key_code: i32,
        /// The typed text for `Char`; empty otherwise.
        text: String,
        modifiers: KeyModifiers,
    },
}
