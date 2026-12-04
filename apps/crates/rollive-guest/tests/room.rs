use rollive_guest::{GUEST_SLOTS, GuestState, Room, RoomError, RoomSettings};
use uuid::Uuid;

#[test]
fn waiting_room_holds_guests_until_admitted() {
    let mut room = Room::default();
    let guest = room.join(" Marta ", "Chrome · macOS", false).unwrap();
    assert_eq!(
        (guest.name.as_str(), guest.state),
        ("Marta", GuestState::Waiting)
    );
    assert_eq!(room.admitted().count(), 0);
    room.admit(guest.id).unwrap();
    assert_eq!(room.admitted().count(), 1);
    assert_eq!(room.remove(guest.id).unwrap().id, guest.id);
    assert_eq!(room.remove(guest.id), Err(RoomError::UnknownGuest));
    assert_eq!(room.admit(Uuid::new_v4()), Err(RoomError::UnknownGuest));
}

#[test]
fn settings_gate_who_may_join() {
    let mut room = Room::default();
    assert_eq!(room.join("  ", "", false), Err(RoomError::NameRequired));
    assert_eq!(
        room.join("Ana", "", true),
        Err(RoomError::AudioOnlyNotAllowed)
    );
    room.settings = RoomSettings {
        waiting_room: false,
        allow_audio_only: true,
    };
    let guest = room.join("Eva", "", true).unwrap();
    assert_eq!(guest.state, GuestState::Admitted);
    assert!(guest.audio_only);
}

#[test]
fn the_studio_holds_at_most_six_guests() {
    let mut room = Room::new(RoomSettings {
        waiting_room: false,
        ..RoomSettings::default()
    });
    for i in 0..GUEST_SLOTS {
        room.join(&format!("g{i}"), "", false).unwrap();
    }
    assert_eq!(room.join("late", "", false), Err(RoomError::Full));
    room.settings.waiting_room = true;
    let waiting = room.join("late", "", false).unwrap();
    assert_eq!(room.admit(waiting.id), Err(RoomError::Full));
}

#[test]
fn admitted_guests_fill_the_lowest_free_slot() {
    let mut room = Room::default();
    let first = room.join("Ana", "", false).unwrap();
    let second = room.join("Luis", "", false).unwrap();
    assert_eq!(first.slot, None);
    room.admit(second.id).unwrap();
    room.admit(first.id).unwrap();
    assert_eq!(room.in_slot(1).map(|g| g.id), Some(second.id));
    assert_eq!(room.in_slot(2).map(|g| g.id), Some(first.id));
    room.remove(second.id).unwrap();
    let third = room.join("Eva", "", false).unwrap();
    room.admit(third.id).unwrap();
    assert_eq!(room.in_slot(1).map(|g| g.id), Some(third.id));
    room.admit(third.id).unwrap();
    assert_eq!(room.in_slot(1).map(|g| g.id), Some(third.id));
}

#[test]
fn a_dropped_guest_gets_its_slot_back_without_waiting() {
    use rollive_guest::RECONNECT_GRACE;
    use std::time::{Duration, Instant};

    let mut room = Room::default();
    let now = Instant::now();
    let first = room.join("Ana", "", false).unwrap();
    let second = room.join("Leo", "", false).unwrap();
    room.admit(first.id).unwrap();
    room.admit(second.id).unwrap();
    room.leave(first.id, Some("ana-token"), now).unwrap();
    let newcomer = room.join("Eva", "", false).unwrap();
    room.admit(newcomer.id).unwrap();
    assert_eq!(
        room.admitted().find(|g| g.id == newcomer.id).unwrap().slot,
        Some(3)
    );
    assert!(room.rejoin("otro", "Ana", "", false, now).is_none());
    let back = room.rejoin("ana-token", "Ana", "", false, now).unwrap();
    assert_eq!((back.state, back.slot), (GuestState::Admitted, Some(1)));
    room.leave(back.id, Some("ana-token"), now).unwrap();
    let late = now + RECONNECT_GRACE + Duration::from_secs(1);
    assert!(room.rejoin("ana-token", "Ana", "", false, late).is_none());
    room.leave(second.id, None, now).unwrap();
    assert_eq!(
        room.leave(second.id, None, now),
        Err(RoomError::UnknownGuest)
    );
}
