use rollive_guest::Room;
use rollive_scene::SceneCollection;

/// `scenes` with every guest-following source named after the guest now in its slot, if any
/// name changed.
pub fn named_after_guests(scenes: &SceneCollection, room: &Room) -> Option<SceneCollection> {
    let mut named = scenes.clone();
    let mut changed = false;
    for guest in room.admitted() {
        if let Some(slot) = guest.slot {
            changed |= named.name_guest_sources(slot, &guest.name);
        }
    }
    changed.then_some(named)
}
