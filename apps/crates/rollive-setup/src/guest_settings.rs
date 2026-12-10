use serde::{Deserialize, Serialize};

use crate::guest_options::GuestOptions;
use crate::room_settings::RoomSettings;

/// Most guests a session can host at once, one per slot.
pub const GUEST_SLOTS: usize = 6;

/// Remote guests of a setup: whether the room opens with it, how it admits guests, and what
/// each slot sends and records.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct GuestSettings {
    pub enabled: bool,
    pub room: RoomSettings,
    pub slots: [GuestOptions; GUEST_SLOTS],
}

impl GuestSettings {
    /// Options of a 1-based slot; slots out of range get the defaults.
    pub fn slot(&self, slot: u8) -> GuestOptions {
        usize::from(slot)
            .checked_sub(1)
            .and_then(|i| self.slots.get(i))
            .copied()
            .unwrap_or_default()
    }
}
