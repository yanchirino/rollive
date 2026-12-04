use serde_json::{Value, json};

use super::walkers::sources;
use crate::guest_settings::GUEST_SLOTS;

/// Guest sources pointed at one session's guest id; they become fixed slots, in source order.
pub fn guest_slots(value: &mut Value) {
    let guests = sources(value).filter(|kind| kind["type"] == "remoteGuest");
    for (slot, kind) in (1..=GUEST_SLOTS).cycle().zip(guests) {
        *kind = json!({ "type": "remoteGuest", "slot": slot });
    }
}
