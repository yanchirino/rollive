mod support;

use rollive_scene::SourceKind;
use rollive_setup::{GuestOptions, GuestSettings};
use serde_json::json;
use support::import_old;

#[test]
fn slot_options_are_one_based_and_default_out_of_range() {
    let mut settings = GuestSettings::default();
    settings.slots[0].iso = false;
    assert!(!settings.slot(1).iso);
    assert_eq!(settings.slot(0), GuestOptions::default());
    assert_eq!(settings.slot(7), GuestOptions::default());
}

#[test]
fn guest_sources_of_one_session_become_slots_in_order() {
    let setup = import_old(9, |value| {
        value.as_object_mut().unwrap().remove("guests");
        value["scenes"]["sources"] = json!([
            {"id": "00000000-0000-0000-0000-000000000001", "name": "A",
             "kind": {"type": "remoteGuest", "guestId": "6f1c"}},
            {"id": "00000000-0000-0000-0000-000000000002", "name": "B",
             "kind": {"type": "remoteGuest", "guestId": ""}}
        ]);
    });
    let kinds: Vec<_> = setup
        .scenes
        .sources
        .iter()
        .map(|s| s.kind.clone())
        .collect();
    assert_eq!(
        kinds,
        [
            SourceKind::RemoteGuest {
                slot: 1,
                follows_guest: true
            },
            SourceKind::RemoteGuest {
                slot: 2,
                follows_guest: true
            }
        ]
    );
    assert_eq!(setup.guests, GuestSettings::default());
}
